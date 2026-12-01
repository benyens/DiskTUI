//! Videos MP4 con ffmpeg, si está instalado: la historia vertical con el audio que sonaba
//! y el wrapped. Sin ffmpeg todo sigue saliendo en GIF, como antes.
//!
//! Los cuadros van a ffmpeg por un tubo a medida que se graban (ocho segundos a 30 cuadros
//! no caben bien en memoria), desde un hilo aparte para no frenar la pantalla. El audio se
//! conoce recién al final: se escribe un WAV y una segunda pasada lo junta con el video,
//! sin volver a codificar la imagen.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc;
use std::thread::JoinHandle;

use anyhow::{Context, Result, anyhow, bail};
use image::RgbImage;

/// Cuadros por segundo de la historia en video.
pub const FPS: f32 = 30.0;
/// Las historias de Instagram y compañía: 1080×1920.
pub const STORY: (u32, u32) = (1080, 1920);

/// ffmpeg y el códec H.264 que tiene, si está instalado (se busca una vez).
pub fn ffmpeg() -> Option<&'static Tool> {
    static FOUND: OnceLock<Option<Tool>> = OnceLock::new();
    FOUND.get_or_init(Tool::find).as_ref()
}

#[derive(Clone, Debug)]
pub struct Tool {
    path: PathBuf,
    /// `libx264` casi siempre; si no está, el de hardware del sistema o, al final, `mpeg4`.
    codec: &'static str,
}

impl Tool {
    fn find() -> Option<Tool> {
        // En el PATH; y en macOS, donde lo deja Homebrew aunque la terminal no lo tenga.
        let mut candidates = vec![PathBuf::from("ffmpeg")];
        if !cfg!(windows) {
            candidates.extend(["/opt/homebrew/bin/ffmpeg", "/usr/local/bin/ffmpeg", "/usr/bin/ffmpeg"].map(PathBuf::from));
        }
        candidates.into_iter().find_map(|path| {
            let out = Command::new(&path).args(["-hide_banner", "-encoders"]).stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
            if !out.status.success() {
                return None;
            }
            let list = String::from_utf8_lossy(&out.stdout);
            let codec = ["libx264", "h264_videotoolbox", "h264_mf"].into_iter().find(|c| list.contains(&format!(" {c} "))).unwrap_or("mpeg4");
            Some(Tool { path, codec })
        })
    }

    fn quality(&self) -> Vec<&'static str> {
        match self.codec {
            "libx264" => vec!["-preset", "veryfast", "-crf", "18"],
            _ => vec!["-b:v", "8M"],
        }
    }
}

/// Un video que se va armando: los cuadros van llegando y ffmpeg los codifica.
pub struct Encoder {
    tool: Tool,
    tx: Option<mpsc::SyncSender<Vec<u8>>>,
    worker: Option<JoinHandle<Result<()>>>,
    /// El video sin audio, de paso.
    temp: PathBuf,
    size: (u32, u32),
}

impl Encoder {
    /// Arranca ffmpeg con cuadros RGB de `size` a `fps`, agrandados a `out` sin suavizar
    /// (pixel art).
    pub fn start(tool: &Tool, size: (u32, u32), fps: f32, out: (u32, u32)) -> Result<Encoder> {
        let temp = temp_path("mp4");
        let mut child = Command::new(&tool.path)
            .args(["-hide_banner", "-loglevel", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgb24"])
            .args(["-s", &format!("{}x{}", size.0, size.1), "-r", &format!("{fps}"), "-i", "pipe:0"])
            .args(["-vf", &format!("scale={}:{}:flags=neighbor", out.0, out.1)])
            .args(["-c:v", tool.codec])
            .args(tool.quality())
            .args(["-pix_fmt", "yuv420p"])
            .arg(&temp)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .context("no se pudo abrir ffmpeg")?;
        let mut stdin = child.stdin.take().ok_or_else(|| anyhow!("ffmpeg sin entrada"))?;
        // Un segundo y medio de cuadros en cola, como mucho.
        let (tx, rx) = mpsc::sync_channel::<Vec<u8>>((fps * 1.5) as usize);
        let worker = std::thread::spawn(move || -> Result<()> {
            for frame in rx {
                if stdin.write_all(&frame).is_err() {
                    break;
                }
            }
            drop(stdin);
            let out = child.wait_with_output()?;
            if !out.status.success() {
                bail!("ffmpeg: {}", last_line(&out.stderr));
            }
            Ok(())
        });
        Ok(Encoder { tool: tool.clone(), tx: Some(tx), worker: Some(worker), temp, size })
    }

    /// Un cuadro más. Las imágenes de otro tamaño se ignoran.
    pub fn frame(&self, img: &RgbImage) {
        if img.dimensions() == self.size
            && let Some(tx) = &self.tx
        {
            let _ = tx.send(img.as_raw().clone());
        }
    }

    /// Cierra el video y, si hay, le pega el audio (cuadros estéreo a `rate`). Bloquea
    /// mientras ffmpeg termina: va en un hilo aparte.
    pub fn finish(mut self, audio: Option<(Vec<[f32; 2]>, u32)>, path: &Path) -> Result<()> {
        drop(self.tx.take());
        let worker = self.worker.take().ok_or_else(|| anyhow!("el video ya se cerró"))?;
        worker.join().map_err(|_| anyhow!("el hilo del video se cayó"))??;
        let wav = temp_path("wav");
        let mut cmd = Command::new(&self.tool.path);
        cmd.args(["-hide_banner", "-loglevel", "error", "-y", "-i"]).arg(&self.temp);
        match audio.filter(|(frames, rate)| !frames.is_empty() && *rate > 0) {
            Some((frames, rate)) => {
                std::fs::write(&wav, crate::clip::wav(&frames, rate)).context("no se pudo escribir el audio")?;
                cmd.arg("-i").arg(&wav).args(["-c:v", "copy", "-c:a", "aac", "-b:a", "192k"]);
            }
            None => {
                cmd.args(["-c", "copy"]);
            }
        }
        // `faststart`: el video empieza a verse antes de bajarlo entero.
        let out = cmd.args(["-movflags", "+faststart"]).arg(path).stdin(Stdio::null()).output().context("no se pudo abrir ffmpeg")?;
        let _ = std::fs::remove_file(&wav);
        if !out.status.success() {
            bail!("ffmpeg: {}", last_line(&out.stderr));
        }
        Ok(())
    }
}

impl Drop for Encoder {
    fn drop(&mut self) {
        // Si nadie lo terminó, ffmpeg se cierra igual y no quedan archivos a medias.
        drop(self.tx.take());
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
        let _ = std::fs::remove_file(&self.temp);
    }
}

/// Un archivo de paso en la carpeta temporal, que no choca con otros.
fn temp_path(ext: &str) -> PathBuf {
    static COUNT: AtomicU32 = AtomicU32::new(0);
    let n = COUNT.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!("disktui-{}-{n}.{ext}", std::process::id()))
}

fn last_line(stderr: &[u8]) -> String {
    String::from_utf8_lossy(stderr).lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("falló sin decir por qué").trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Con ffmpeg instalado: dos segundos de video con un tono de audio quedan como MP4 de
    /// 1080×1920 con imagen y sonido. Sin ffmpeg, se salta.
    #[test]
    fn makes_a_story_mp4_with_sound() {
        let Some(tool) = ffmpeg() else {
            eprintln!("sin ffmpeg: se salta");
            return;
        };
        let enc = Encoder::start(tool, (432, 768), FPS, STORY).unwrap();
        for i in 0..(2.0 * FPS) as u32 {
            let shade = (i * 4) as u8;
            enc.frame(&RgbImage::from_pixel(432, 768, image::Rgb([shade, 40, 200 - shade])));
        }
        let tone: Vec<[f32; 2]> = (0..88_200).map(|n| {
            let s = (n as f32 * 440.0 * std::f32::consts::TAU / 44_100.0).sin() * 0.3;
            [s, s]
        }).collect();
        let path = temp_path("mp4");
        enc.finish(Some((tone, 44_100)), &path).unwrap();
        let bytes = std::fs::read(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        assert!(bytes.len() > 2_000, "{} bytes", bytes.len());
        // Un MP4 con pista de video (avc1 o mp4v) y de audio (mp4a), y `moov` adelante.
        let has = |tag: &[u8]| bytes.windows(tag.len()).any(|w| w == tag);
        assert!(has(b"ftyp") && has(b"moov") && has(b"mp4a"));
        assert!(has(b"avc1") || has(b"mp4v"));
        let moov = bytes.windows(4).position(|w| w == b"moov").unwrap();
        let mdat = bytes.windows(4).position(|w| w == b"mdat").unwrap();
        assert!(moov < mdat, "faststart");
    }

    #[test]
    fn an_unfinished_video_leaves_no_temp_file() {
        let Some(tool) = ffmpeg() else { return };
        let enc = Encoder::start(tool, (16, 16), 10.0, (32, 32)).unwrap();
        enc.frame(&RgbImage::new(16, 16));
        let temp = enc.temp.clone();
        drop(enc);
        assert!(!temp.exists());
    }
}

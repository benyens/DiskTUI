//! Postal: guarda la escena actual como imagen PNG, o unos segundos de ella como GIF.

use std::path::{Path, PathBuf};
use std::sync::{Arc, mpsc};

use anyhow::{Context, Result, anyhow};

use crate::canvas::Canvas;
use crate::clip::ClipRing;
use crate::color::Rgb;
use crate::palette::{Cover, Palette};
use crate::text;

/// Deja solo caracteres seguros para un nombre de archivo.
pub fn file_stem(artist: &str, title: &str) -> String {
    let raw = if artist.trim().is_empty() { title.to_string() } else { format!("{artist} - {title}") };
    let clean: String = raw
        .chars()
        .map(|c| if c.is_alphanumeric() || " -_.()".contains(c) { c } else { '_' })
        .collect();
    let clean = clean.trim().trim_matches('.').to_string();
    let short: String = clean.chars().take(80).collect();
    if short.is_empty() { "disktui".into() } else { short }
}

/// Ruta nueva en `~/Pictures/DiskTUI/` para esta canción, con la extensión dada.
pub fn target(artist: &str, title: &str, extension: &str) -> Result<PathBuf> {
    let dir = crate::paths::pictures_dir().ok_or_else(|| anyhow!("no se conoce la carpeta personal"))?;
    std::fs::create_dir_all(&dir).with_context(|| format!("no se pudo crear {}", dir.display()))?;
    // La hora evita pisar un archivo anterior de la misma canción.
    let stamp = crate::paths::stamp();
    Ok(dir.join(format!("{} {stamp}.{extension}", file_stem(artist, title))))
}

/// Guarda el lienzo en `~/Pictures/DiskTUI/` y devuelve la ruta. Con `quote` (la línea de
/// la letra que sonaba), la lleva abajo como subtítulo.
pub fn save(canvas: &Canvas, artist: &str, title: &str, quote: Option<&str>) -> Result<PathBuf> {
    let path = target(artist, title, "png")?;
    let mut img = canvas.to_image();
    if let Some(q) = quote {
        subtitle(&mut img, q);
    }
    img.save(&path).with_context(|| format!("no se pudo guardar {}", path.display()))?;
    Ok(path)
}

/// Fondo de pantalla: la escena se dibuja en un lienzo de estas celdas (480×270 píxeles)
/// y cada píxel sale como un cuadrado de 8×8: 3840×2160, 4K en pixel art.
pub const WALLPAPER: (usize, usize) = (480, 135);

/// Guarda el fondo de pantalla en segundo plano (codificar 4K toma un momento); la ruta
/// llega por el canal.
pub fn wallpaper(canvas: Canvas, artist: &str, title: &str) -> mpsc::Receiver<Result<PathBuf>> {
    let (tx, rx) = mpsc::channel();
    let name = format!("{title} (fondo 4K)");
    let artist = artist.to_string();
    std::thread::spawn(move || {
        let result = target(&artist, &name, "png").and_then(|path| {
            canvas.to_image().save(&path).with_context(|| format!("no se pudo guardar {}", path.display()))?;
            Ok(path)
        });
        let _ = tx.send(result);
    });
    rx
}

/// Escribe `line` abajo de la imagen, como subtítulo de película: una franja oscura y el
/// texto centrado, en uno o dos renglones (más chico si no cabe).
pub fn subtitle(img: &mut image::RgbImage, line: &str) {
    let line = line.trim();
    if line.is_empty() || img.width() < 64 || img.height() < 48 {
        return;
    }
    let (w, h) = img.dimensions();
    // Letra doble si cabe en dos renglones; si no, normal.
    let (scale, lines) = [2u32, 1]
        .into_iter()
        .map(|s| (s, crate::karaoke::wrap(line, (w.saturating_sub(24) / (8 * s)) as usize)))
        .find(|(_, l)| l.len() <= 2)
        .unwrap_or_else(|| (1, crate::karaoke::wrap(line, (w.saturating_sub(24) / 8) as usize).into_iter().take(2).collect()));
    let line_h = 12 * scale;
    let block = lines.len() as u32 * line_h;
    let top = h.saturating_sub(block + 14 * scale);
    // Franja que oscurece de a poco hacia arriba.
    for y in top.saturating_sub(10)..h {
        let k = if y < top { (y + 10 - top) as f32 / 10.0 } else { 1.0 } * 0.6;
        for x in 0..w {
            let p = img.get_pixel_mut(x, y);
            for c in p.0.iter_mut() {
                *c = (*c as f32 * (1.0 - k)) as u8;
            }
        }
    }
    for (i, l) in lines.iter().enumerate() {
        let quoted = if lines.len() == 1 { format!("\u{ab} {l} \u{bb}") } else { l.clone() };
        text::draw_centered(img, w as i64 / 2, (top + 6 + i as u32 * line_h) as i64, &quoted, Rgb(1.0, 0.97, 0.92), scale);
    }
}

/// Duración máxima de un GIF y cuadros por segundo.
pub const GIF_SECONDS: f32 = 8.0;
const GIF_FPS: f32 = 10.0;
/// Ancho máximo del GIF en píxeles; los lienzos más anchos se reducen a la mitad.
const GIF_MAX_WIDTH: u32 = 720;

/// Lienzo para el GIF vertical, en celdas: con la franja del título queda en 9:16.
pub const VERTICAL: (usize, usize) = (54, 40);
/// Alto de la franja del título en el GIF vertical, en píxeles.
const CAPTION_HEIGHT: u32 = 128;

/// Franja de abajo del GIF vertical: carátula, título y artista.
pub struct Caption {
    cover: Option<image::RgbImage>,
    background: Rgb,
    title_color: Rgb,
    artist_color: Rgb,
}

impl Caption {
    pub fn new(cover: Option<&Cover>, pal: &Palette) -> Self {
        let background = pal.bg_bottom.scale(0.6);
        Caption {
            cover: cover.map(|c| c.to_image(96)),
            background,
            title_color: background.mix(Rgb::WHITE, 0.92),
            artist_color: background.mix(Rgb::WHITE, 0.55),
        }
    }

    /// Pega la franja bajo la imagen de la escena.
    fn compose(&self, scene: &image::RgbImage, artist: &str, title: &str) -> image::RgbImage {
        let (w, h) = (scene.width(), scene.height());
        let (r, g, b) = self.background.to_u8();
        let mut img = image::RgbImage::from_pixel(w, h + CAPTION_HEIGHT, image::Rgb([r, g, b]));
        image::imageops::replace(&mut img, scene, 0, 0);
        let mut x = 16i64;
        if let Some(cover) = &self.cover {
            image::imageops::replace(&mut img, cover, 16, (h + 16) as i64);
            x += cover.width() as i64 + 16;
        }
        let room = w.saturating_sub(x as u32 + 12);
        text::draw(&mut img, x, (h + 30) as i64, &text::fit(title, room, 2), self.title_color, 2);
        text::draw(&mut img, x, (h + 60) as i64, &text::fit(artist, room, 1), self.artist_color, 1);
        text::draw(&mut img, x, (h + 96) as i64, "DiskTUI", self.artist_color.mix(self.background, 0.4), 1);
        img
    }
}

/// Grabación en curso: junta cuadros de la escena para armar un GIF o, la vertical con
/// ffmpeg instalado, un video MP4 con el audio que sonaba.
pub struct Recording {
    sink: Sink,
    clock: f32,
    artist: String,
    title: String,
    /// Vertical: franja con el título bajo la escena.
    caption: Option<Caption>,
}

enum Sink {
    Gif(Vec<image::RgbaImage>),
    Video {
        encoder: crate::video::Encoder,
        frames: usize,
        /// De dónde sale el audio y desde qué cuadro del anillo.
        audio: Option<(Arc<ClipRing>, u64)>,
    },
}

/// Cuánto se adelanta el audio respecto de la imagen: la escena reacciona un poco después
/// de que el sonido llega (lo que tarda el análisis).
const AUDIO_LEAD: f32 = 0.04;

impl Recording {
    pub fn new(artist: &str, title: &str) -> Self {
        // El primer cuadro se toma de inmediato.
        Recording { sink: Sink::Gif(Vec::new()), clock: 1.0 / GIF_FPS, artist: artist.into(), title: title.into(), caption: None }
    }

    /// Vertical (9:16) con carátula, título y artista abajo. La escena se dibuja en un
    /// lienzo de [`VERTICAL`] celdas. Con ffmpeg sale en MP4 con el sonido de `clip`; sin
    /// ffmpeg, en GIF.
    pub fn vertical(artist: &str, title: &str, caption: Caption, clip: Option<Arc<ClipRing>>) -> Self {
        Self::vertical_with(artist, title, caption, clip, crate::video::ffmpeg())
    }

    fn vertical_with(artist: &str, title: &str, caption: Caption, clip: Option<Arc<ClipRing>>, ffmpeg: Option<&crate::video::Tool>) -> Self {
        let size = ((VERTICAL.0 * 8) as u32, (VERTICAL.1 * 16) as u32 + CAPTION_HEIGHT);
        let video = ffmpeg.and_then(|tool| crate::video::Encoder::start(tool, size, crate::video::FPS, crate::video::STORY).ok());
        let mut rec = Recording { caption: Some(caption), ..Recording::new(artist, title) };
        if let Some(encoder) = video {
            let audio = clip.map(|clip| {
                let lead = (AUDIO_LEAD * clip.sample_rate() as f32) as u64;
                let start = clip.written().saturating_sub(lead);
                (clip, start)
            });
            rec.sink = Sink::Video { encoder, frames: 0, audio };
            rec.clock = 1.0 / crate::video::FPS;
        }
        rec
    }

    pub fn is_vertical(&self) -> bool {
        self.caption.is_some()
    }

    /// Sale en video (MP4), no en GIF.
    pub fn is_video(&self) -> bool {
        matches!(self.sink, Sink::Video { .. })
    }

    fn fps(&self) -> f32 {
        if self.is_video() { crate::video::FPS } else { GIF_FPS }
    }

    fn taken(&self) -> usize {
        match &self.sink {
            Sink::Gif(frames) => frames.len(),
            Sink::Video { frames, .. } => *frames,
        }
    }

    /// Toma un cuadro si ya toca. Devuelve `true` cuando la grabación está completa.
    /// `quote`: la línea de la letra que suena, que va de subtítulo.
    pub fn capture(&mut self, canvas: &Canvas, dt: f32, quote: Option<&str>) -> bool {
        let period = 1.0 / self.fps();
        let total = (GIF_SECONDS * self.fps()) as usize;
        self.clock += dt;
        // Si la pantalla va más lenta que el video, el cuadro se repite: así el video dura
        // lo que de verdad pasó y el audio calza.
        let mut due = 0;
        while self.clock >= period {
            self.clock -= period;
            due += 1;
        }
        let due = due.min(total.saturating_sub(self.taken()));
        if due > 0 {
            let mut full = canvas.to_image();
            if let Some(q) = quote {
                subtitle(&mut full, q);
            }
            if let Some(caption) = &self.caption {
                full = caption.compose(&full, &self.artist, &self.title);
            }
            match &mut self.sink {
                Sink::Gif(frames) => {
                    // Todos los cuadros deben medir lo mismo: si la ventana cambió, se corta ahí.
                    let (w, h) = if full.width() > GIF_MAX_WIDTH { (full.width() / 2, full.height() / 2) } else { full.dimensions() };
                    if frames.first().is_some_and(|first| first.dimensions() != (w, h)) {
                        return true;
                    }
                    let small = if (w, h) == full.dimensions() { full } else { image::imageops::resize(&full, w, h, image::imageops::FilterType::Triangle) };
                    let frame = image::DynamicImage::ImageRgb8(small).into_rgba8();
                    for _ in 1..due {
                        frames.push(frame.clone());
                    }
                    frames.push(frame);
                }
                Sink::Video { encoder, frames, .. } => {
                    for _ in 0..due {
                        encoder.frame(&full);
                    }
                    *frames += due;
                }
            }
        }
        self.taken() >= total
    }

    /// Codifica y guarda en segundo plano; el resultado llega por el canal.
    pub fn finish(self) -> mpsc::Receiver<Result<PathBuf>> {
        let (tx, rx) = mpsc::channel();
        let name = if self.caption.is_some() { format!("{} (vertical)", self.title) } else { self.title.clone() };
        match self.sink {
            Sink::Gif(frames) => {
                let artist = self.artist;
                std::thread::spawn(move || {
                    let result = target(&artist, &name, "gif").and_then(|path| {
                        encode_gif(frames, &path)?;
                        Ok(path)
                    });
                    let _ = tx.send(result);
                });
            }
            Sink::Video { encoder, frames, audio } => {
                // El audio se copia ya, antes de que el anillo lo pise.
                let audio = take_audio(audio, frames);
                let artist = self.artist;
                std::thread::spawn(move || {
                    let result = target(&artist, &name, "mp4").and_then(|path| {
                        encoder.finish(audio, &path)?;
                        Ok(path)
                    });
                    let _ = tx.send(result);
                });
            }
        }
        rx
    }
}

/// El audio que sonó mientras se grababan `frames` cuadros de video: desde la marca del
/// anillo, lo que dura el video.
fn take_audio(audio: Option<(Arc<ClipRing>, u64)>, frames: usize) -> Option<(Vec<[f32; 2]>, u32)> {
    let (clip, start) = audio?;
    let rate = clip.sample_rate();
    let seconds = frames as f32 / crate::video::FPS;
    let end = start + (seconds * rate as f32) as u64;
    clip.copy(start, end).map(|samples| (samples, rate))
}

fn encode_gif(frames: Vec<image::RgbaImage>, path: &Path) -> Result<()> {
    encode_gif_at(frames, path, GIF_FPS)
}

/// Codifica los cuadros como GIF que se repite, a `fps` cuadros por segundo.
pub fn encode_gif_at(frames: Vec<image::RgbaImage>, path: &Path, fps: f32) -> Result<()> {
    use image::codecs::gif::{GifEncoder, Repeat};
    if frames.is_empty() {
        return Err(anyhow!("la grabación quedó vacía"));
    }
    let file = std::fs::File::create(path).with_context(|| format!("no se pudo crear {}", path.display()))?;
    let mut encoder = GifEncoder::new_with_speed(std::io::BufWriter::new(file), 10);
    encoder.set_repeat(Repeat::Infinite)?;
    let delay = image::Delay::from_numer_denom_ms((1000.0 / fps) as u32, 1);
    for frame in frames {
        encoder.encode_frame(image::Frame::from_parts(frame, 0, 0, delay))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subtitles_darken_the_bottom_and_write_the_line() {
        let mut img = image::RgbImage::from_pixel(400, 200, image::Rgb([200, 200, 200]));
        subtitle(&mut img, "y el disco gira lento mientras pienso en ti");
        // Arriba queda igual; abajo, más oscuro, con letras claras encima.
        assert_eq!(img.get_pixel(10, 10).0, [200, 200, 200]);
        let bottom: Vec<_> = (150..200).flat_map(|y| (0..400).map(move |x| (x, y))).map(|(x, y)| img.get_pixel(x, y).0[0]).collect();
        assert!(bottom.iter().any(|&v| v < 100));
        assert!(bottom.iter().any(|&v| v > 230));
        // Nada que hacer con una línea vacía o una imagen mínima.
        let mut tiny = image::RgbImage::new(10, 10);
        subtitle(&mut tiny, "hola");
        assert!(tiny.pixels().all(|p| p.0 == [0, 0, 0]));
    }

    #[test]
    fn the_wallpaper_canvas_exports_as_4k() {
        let canvas = Canvas::new(WALLPAPER.0, WALLPAPER.1);
        assert_eq!(canvas.to_image().dimensions(), (3840, 2160));
    }

    #[test]
    fn file_names_are_safe() {
        assert_eq!(file_stem("AC/DC", "T.N.T."), "AC_DC - T.N.T");
        assert_eq!(file_stem("", "Canción: ¿qué?"), "Canción_ _qué_");
        assert_eq!(file_stem("", "///"), "___");
        assert_eq!(file_stem("", ""), "disktui");
        assert!(file_stem("a", &"x".repeat(300)).chars().count() <= 80);
    }

    #[test]
    fn recording_becomes_an_animated_gif() {
        let mut canvas = Canvas::new(20, 6);
        let mut recording = Recording::new("Banda", "Tema");
        let mut done = false;
        let mut steps = 0;
        while !done {
            canvas.clear(|x, _| crate::color::Rgb(x as f32 / 20.0, steps as f32 / 500.0, 0.3));
            done = recording.capture(&canvas, 1.0 / 60.0, None);
            steps += 1;
            assert!(steps < 2000, "la grabación no termina");
        }
        let Sink::Gif(mut frames) = recording.sink else { panic!("sin ffmpeg es GIF") };
        assert_eq!(frames.len(), (GIF_SECONDS * GIF_FPS) as usize);
        // Dura lo que dice: a 60 cuadros por segundo, unos 8 segundos.
        assert!((steps as f32 / 60.0 - GIF_SECONDS).abs() < 0.5, "{steps} pasos");

        let path = std::env::temp_dir().join(format!("disktui-test-{}.gif", std::process::id()));
        frames.truncate(5);
        encode_gif(frames, &path).expect("codificar");
        let bytes = std::fs::read(&path).expect("leer");
        let _ = std::fs::remove_file(&path);
        assert!(bytes.starts_with(b"GIF89a"));
        let decoder = image::codecs::gif::GifDecoder::new(std::io::Cursor::new(bytes)).expect("decodificar");
        use image::AnimationDecoder;
        assert_eq!(decoder.into_frames().count(), 5);
    }

    #[test]
    fn recording_stops_if_the_window_changes_size() {
        let mut recording = Recording::new("", "x");
        assert!(!recording.capture(&Canvas::new(20, 6), 0.2, None));
        assert!(recording.capture(&Canvas::new(30, 6), 0.2, None));
        let Sink::Gif(frames) = &recording.sink else { panic!() };
        assert!(!frames.is_empty() && frames.iter().all(|f| f.width() == frames[0].width()));
    }

    #[test]
    fn a_slow_screen_repeats_frames_to_keep_real_time() {
        // A 4 cuadros por segundo de pantalla, el GIF (10 por segundo) igual dura 8 s.
        let mut recording = Recording::new("", "x");
        let canvas = Canvas::new(8, 4);
        let mut steps = 0;
        while !recording.capture(&canvas, 0.25, None) {
            steps += 1;
        }
        assert!((steps as f32 * 0.25 - GIF_SECONDS).abs() <= 0.5, "{steps}");
        assert_eq!(recording.taken(), (GIF_SECONDS * GIF_FPS) as usize);
    }

    #[test]
    fn the_audio_is_what_sounded_while_recording() {
        use std::sync::atomic::AtomicU32;
        let clip = Arc::new(ClipRing::new(Arc::new(AtomicU32::new(1000))));
        for i in 0..500 {
            clip.push(i as f32, 0.0);
        }
        let start = clip.written();
        for i in 500..12_000 {
            clip.push(i as f32, 0.0);
        }
        // 2 s de video a 30 cuadros: 2000 cuadros de audio a 1 kHz, desde la marca.
        let (samples, rate) = take_audio(Some((clip, start)), 60).unwrap();
        assert_eq!(rate, 1000);
        assert_eq!(samples.len(), 2000);
        assert_eq!(samples[0][0], 500.0);
        assert!(take_audio(None, 60).is_none());
    }

    /// Con ffmpeg: la vertical sale en video, a 30 cuadros por segundo, y toma el audio
    /// desde un poco antes de empezar (lo que tarda la escena en reaccionar).
    #[test]
    fn with_ffmpeg_the_vertical_is_a_video_with_sound() {
        use std::sync::atomic::AtomicU32;
        let Some(tool) = crate::video::ffmpeg() else { return };
        let clip = Arc::new(ClipRing::new(Arc::new(AtomicU32::new(48_000))));
        for _ in 0..48_000 {
            clip.push(0.1, 0.1);
        }
        let mut recording = Recording::vertical_with("Banda", "Tema", Caption::new(None, &Palette::default()), Some(clip.clone()), Some(tool));
        assert!(recording.is_video());
        let Sink::Video { audio: Some((_, start)), .. } = &recording.sink else { panic!() };
        assert_eq!(*start, 48_000 - (AUDIO_LEAD * 48_000.0) as u64);
        let canvas = Canvas::new(VERTICAL.0, VERTICAL.1);
        // El primer cuadro va de inmediato; después, medio segundo a 30 por segundo.
        recording.capture(&canvas, 0.5, None);
        assert_eq!(recording.taken(), 16);
    }

    #[test]
    fn vertical_gif_is_nine_by_sixteen_with_the_caption() {
        let mut canvas = Canvas::new(VERTICAL.0, VERTICAL.1);
        canvas.clear(|_, _| Rgb(0.2, 0.3, 0.5));
        let mut recording = Recording::vertical_with("Banda", "Una canción", Caption::new(None, &Palette::default()), None, None);
        recording.capture(&canvas, 0.05, None);
        let Sink::Gif(frames) = &recording.sink else { panic!() };
        let frame = &frames[0];
        assert_eq!(frame.width() * 16, frame.height() * 9, "{}x{}", frame.width(), frame.height());
        // La franja de abajo no es la escena: tiene el fondo del pie y texto.
        let caption_row: Vec<_> = (0..frame.width()).map(|x| frame.get_pixel(x, frame.height() - 90)).collect();
        assert!(caption_row.iter().any(|p| p[0] > 200), "no hay texto en la franja");
    }
}

//! Wrapped: el resumen del herbario como GIF vertical para historias (tecla `w` en el
//! resumen, que se abre con `r` en el herbario).
//!
//! Una tarjeta tras otra, cada una sobre una escena animada y apagada: cuántas canciones,
//! los artistas, el ánimo, la más repetida con el tempo, el día con más música y un
//! cierre. Arriba, las rayitas de las historias que se van llenando. Los números cuentan
//! hacia arriba y las barras crecen al entrar cada tarjeta.
//!
//! Las escenas se animan con las bandas del demo (no hay audio aquí), con el ánimo de cada
//! tarjeta. Todo se arma y se codifica en un hilo aparte. Con ffmpeg instalado sale en MP4
//! de 1080×1920 a 24 cuadros por segundo (sin sonido: la música se la pones en la app);
//! si no, en GIF.

use std::path::PathBuf;
use std::sync::mpsc;

use anyhow::{Result, anyhow};
use image::RgbImage;

use crate::canvas::Canvas;
use crate::color::Rgb;
use crate::garden::Garden;
use crate::mood::Mood;
use crate::palette::Palette;
use crate::scene::{Frame, SceneKind};
use crate::stage::Stage;
use crate::summary::{Period, Summary, mood_color, pretty_date};
use crate::text;

/// La escena se dibuja en este lienzo: 45×40 celdas son 360×640 píxeles (9:16).
const CELLS: (usize, usize) = (45, 40);

/// Ritmo de las tarjetas según el formato.
struct Pace {
    fps: f32,
    /// Cuadros por tarjeta.
    card_frames: usize,
}

/// GIF: 8 cuadros por segundo, dos segundos por tarjeta (más, y pesa demasiado).
const GIF_PACE: Pace = Pace { fps: 8.0, card_frames: 16 };
/// Video: 24 cuadros por segundo, dos segundos y medio por tarjeta.
const VIDEO_PACE: Pace = Pace { fps: 24.0, card_frames: 60 };
/// Cuánto se ve la escena detrás del texto.
const BACKDROP: f32 = 0.38;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Card {
    Title,
    Songs,
    Artists,
    Moods,
    TopSong,
    Day,
    Outro,
}

/// Las tarjetas que tienen algo que contar.
fn cards(s: &Summary) -> Vec<Card> {
    let mut out = vec![Card::Title, Card::Songs];
    if !s.artists.is_empty() {
        out.push(Card::Artists);
    }
    if s.moods.iter().any(|(_, n)| *n > 0) {
        out.push(Card::Moods);
    }
    if s.top_song.is_some() || s.bpm.is_some() {
        out.push(Card::TopSong);
    }
    if s.best_day.is_some() {
        out.push(Card::Day);
    }
    out.push(Card::Outro);
    out
}

/// El ánimo que más sonó.
fn main_mood(s: &Summary) -> Mood {
    s.moods.iter().max_by_key(|(_, n)| *n).map(|(m, _)| *m).unwrap_or(Mood::Happy)
}

/// Escena, ánimo y color de cada tarjeta.
fn look(card: Card, s: &Summary) -> (SceneKind, Mood, Rgb) {
    match card {
        Card::Title => (SceneKind::Garden, Mood::Happy, Rgb(0.96, 0.42, 0.64)),
        Card::Songs => (SceneKind::City, Mood::Intense, Rgb(1.0, 0.80, 0.34)),
        Card::Artists => (SceneKind::Concert, Mood::Happy, Rgb(0.40, 0.85, 1.0)),
        Card::Moods => {
            let mood = main_mood(s);
            (SceneKind::for_mood(mood), mood, mood_color(mood))
        }
        Card::TopSong => (SceneKind::Lofi, Mood::Nostalgic, Rgb(0.72, 0.58, 1.0)),
        Card::Day => (SceneKind::Fireworks, Mood::Happy, Rgb(1.0, 0.60, 0.35)),
        Card::Outro => (SceneKind::Sakura, Mood::Serene, Rgb(0.96, 0.42, 0.64)),
    }
}

/// Todos los cuadros del GIF.
pub fn frames(s: &Summary, period: Period) -> Vec<RgbImage> {
    let mut out = Vec::with_capacity(cards(s).len() * GIF_PACE.card_frames);
    render(s, period, &GIF_PACE, |frame| out.push(frame));
    out
}

/// Arma los cuadros uno por uno y se los pasa a `emit` (al video van directo, sin juntarlos
/// en memoria).
fn render(s: &Summary, period: Period, pace: &Pace, mut emit: impl FnMut(RgbImage)) {
    let list = cards(s);
    for (index, card) in list.iter().enumerate() {
        let (kind, mood, color) = look(*card, s);
        let pal = Palette { petal: color, petal_light: color.mix(Rgb::WHITE, 0.4), ..Palette::default() };
        let seed = 0x3A7B_0000 + index as u64 * 7919 + s.songs as u64;
        let mut stage = Stage::new(seed, Garden::new(seed, 3, None));
        let mut canvas = Canvas::new(CELLS.0, CELLS.1);
        let song = crate::demo::song_for(mood);
        let dt = 1.0 / pace.fps;
        let mut t = 20.0;
        let step = |stage: &mut Stage, t: f32| {
            let bands = crate::analysis::Bands { song, ..crate::demo::bands_at(t, 75.0, dt) };
            let frame = Frame { dt, bands: &bands, progress: Some(0.55), song_len: 180.0, playing: true };
            stage.update(&frame, CELLS.0, CELLS.1);
        };
        // Un rato antes, para que la escena ya esté viva (flores, fuegos, público).
        for _ in 0..(4.0 * pace.fps) as usize {
            step(&mut stage, t);
            t += dt;
        }
        for f in 0..pace.card_frames {
            step(&mut stage, t);
            t += dt;
            stage.draw(kind, &mut canvas, &pal);
            let mut img = canvas.to_image();
            // Escena apagada y, al entrar la tarjeta, medio segundo de fundido desde negro.
            let fade = BACKDROP * ((f + 1) as f32 / (pace.fps * 0.5)).min(1.0);
            for p in img.pixels_mut() {
                for c in &mut p.0 {
                    *c = (*c as f32 * fade) as u8;
                }
            }
            let grow = ((f + 1) as f32 / (pace.card_frames as f32 * 0.55)).min(1.0);
            let grow = 1.0 - (1.0 - grow).powi(3);
            draw_card(&mut img, *card, s, period, color, grow);
            stories_bar(&mut img, list.len(), index, (f + 1) as f32 / pace.card_frames as f32);
            emit(img);
        }
    }
}

/// Arma y guarda el GIF en segundo plano; la ruta llega por el canal.
pub fn save(summary: Summary, period: Period) -> mpsc::Receiver<Result<PathBuf>> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let name = format!("Wrapped {}", period.name());
        let result = if summary.songs == 0 {
            Err(anyhow!("no hay canciones en {}", period.name()))
        } else if let Some(tool) = crate::video::ffmpeg() {
            crate::postcard::target("", &name, "mp4").and_then(|path| {
                let encoder = crate::video::Encoder::start(tool, (CELLS.0 as u32 * 8, CELLS.1 as u32 * 16), VIDEO_PACE.fps, crate::video::STORY)?;
                render(&summary, period, &VIDEO_PACE, |frame| encoder.frame(&frame));
                encoder.finish(None, &path)?;
                Ok(path)
            })
        } else {
            crate::postcard::target("", &name, "gif").and_then(|path| {
                let frames = frames(&summary, period).into_iter().map(|f| image::DynamicImage::ImageRgb8(f).into_rgba8()).collect();
                crate::postcard::encode_gif_at(frames, &path, GIF_PACE.fps)?;
                Ok(path)
            })
        };
        let _ = tx.send(result);
    });
    rx
}

/// Las rayitas de arriba, como en las historias: las pasadas llenas, la actual llenándose.
fn stories_bar(img: &mut RgbImage, n: usize, current: usize, progress: f32) {
    let (w, margin, gap) = (img.width() as f32, 12.0, 4.0);
    let seg = (w - 2.0 * margin - gap * (n as f32 - 1.0)) / n as f32;
    for i in 0..n {
        let x0 = margin + i as f32 * (seg + gap);
        let filled = if i < current { 1.0 } else if i == current { progress } else { 0.0 };
        for x in x0 as u32..(x0 + seg) as u32 {
            let on = (x as f32 - x0) < seg * filled;
            for y in 10..13 {
                let v = if on { 235 } else { 90 };
                img.put_pixel(x, y, image::Rgb([v, v, v]));
            }
        }
    }
}

/// Texto con sombra, para que se lea sobre la escena.
fn write(img: &mut RgbImage, x: i64, y: i64, line: &str, color: Rgb, scale: u32) {
    let line = clean(line);
    text::draw(img, x + scale as i64, y + scale as i64, &line, Rgb::BLACK, scale);
    text::draw(img, x, y, &line, color, scale);
}

fn centered(img: &mut RgbImage, y: i64, line: &str, color: Rgb, scale: u32) {
    let w = text::width(&clean(line), scale) as i64;
    write(img, (img.width() as i64 - w) / 2, y, line, color, scale);
}

/// Centrado y partido en renglones que quepan; devuelve dónde sigue. Si una palabra sola
/// no cabe, baja la escala.
fn paragraph(img: &mut RgbImage, y: i64, line: &str, color: Rgb, scale: u32, max_lines: usize) -> i64 {
    let room = img.width().saturating_sub(40);
    let mut scale = scale;
    while scale > 1 && line.split_whitespace().any(|word| text::width(word, scale) > room) {
        scale -= 1;
    }
    let per_line = (room / (8 * scale)) as usize;
    let mut y = y;
    let lines = crate::karaoke::wrap(line, per_line);
    for (i, l) in lines.iter().take(max_lines).enumerate() {
        let last = i + 1 == max_lines && lines.len() > max_lines;
        let l = if last { format!("{}...", l.trim_end_matches('.')) } else { l.clone() };
        centered(img, y, &text::fit(&l, room, scale), color, scale);
        y += 11 * scale as i64;
    }
    y
}

/// La fuente no tiene estrellas, sostenidos ni bemoles.
fn clean(line: &str) -> String {
    line.replace('★', "*").replace('♯', "#").replace('♭', "b")
}

/// Una barra que crece: fondo tenue y lo lleno de `color`.
fn bar(img: &mut RgbImage, x: u32, y: u32, w: u32, h: u32, frac: f32, color: Rgb) {
    let filled = (w as f32 * frac.clamp(0.0, 1.0)).round() as u32;
    let (r, g, b) = color.to_u8();
    for px in x..(x + w).min(img.width()) {
        for py in y..(y + h).min(img.height()) {
            let p = if px - x < filled { image::Rgb([r, g, b]) } else { image::Rgb([60, 60, 70]) };
            img.put_pixel(px, py, p);
        }
    }
}

fn draw_card(img: &mut RgbImage, card: Card, s: &Summary, period: Period, color: Rgb, grow: f32) {
    let white = Rgb(0.96, 0.96, 0.96);
    let dim = Rgb(0.72, 0.72, 0.76);
    let plural = |n: usize, one: &str, many: &str| if n == 1 { one.to_string() } else { many.to_string() };
    let count = |n: usize| ((n as f32 * grow).round() as usize).to_string();
    centered(img, 28, &format!("DiskTUI · {}", period.name()), dim, 1);
    match card {
        Card::Title => {
            centered(img, 230, "Tu música", color, 4);
            centered(img, 290, period.name(), white, 3);
            paragraph(img, 340, "en flores, escenas y pulsos", dim, 2, 2);
        }
        Card::Songs => {
            centered(img, 190, "Escuchaste", white, 2);
            centered(img, 230, &count(s.songs), color, 8);
            centered(img, 320, &plural(s.songs, "canción", "canciones"), white, 3);
            centered(img, 370, &format!("{} {}", s.distinct, plural(s.distinct, "distinta", "distintas")), dim, 2);
            if s.favorites > 0 {
                centered(img, 400, &format!("★ {} {}", s.favorites, plural(s.favorites, "favorita", "favoritas")), color, 2);
            }
        }
        Card::Artists => {
            centered(img, 140, "Tus artistas", color, 3);
            let top = s.artists.first().map(|(_, n)| *n).unwrap_or(1).max(1);
            for (i, (artist, n)) in s.artists.iter().take(5).enumerate() {
                let y = 210 + i as i64 * 76;
                write(img, 24, y, &format!("{}", i + 1), color, 3);
                let room = img.width().saturating_sub(70 + 24);
                write(img, 64, y, &text::fit(artist, room, 2), if i == 0 { white } else { dim }, 2);
                let frac = *n as f32 / top as f32 * grow;
                bar(img, 64, (y + 26) as u32, room.saturating_sub(48), 8, frac, color);
                write(img, (img.width() - 52) as i64, y + 22, &n.to_string(), dim, 2);
            }
        }
        Card::Moods => {
            let mood = main_mood(s);
            centered(img, 140, "Tu ánimo", white, 3);
            centered(img, 190, "sobre todo", dim, 2);
            centered(img, 222, mood.name(), color, 4);
            let top = s.moods.iter().map(|(_, n)| *n).max().unwrap_or(1).max(1);
            for (i, (m, n)) in s.moods.iter().enumerate() {
                let y = 310 + i as i64 * 44;
                write(img, 24, y, m.name(), if *m == mood { white } else { dim }, 2);
                bar(img, 196, (y + 2) as u32, 110, 12, *n as f32 / top as f32 * grow, mood_color(*m));
                write(img, 316, y, &n.to_string(), dim, 2);
            }
        }
        Card::TopSong => {
            let mut y = 150;
            if let Some((title, artist, n)) = &s.top_song {
                centered(img, y, "La que más sonó", white, 2);
                y = paragraph(img, y + 40, title, color, 3, 3);
                y = paragraph(img, y + 6, artist, dim, 2, 2);
                centered(img, y + 10, &format!("{} veces", count(*n)), white, 2);
                y += 70;
            }
            if let Some((avg, lo, hi)) = s.bpm {
                centered(img, y, "Tempo promedio", white, 2);
                centered(img, y + 32, &format!("{} BPM", count(avg.round() as usize)), color, 4);
                centered(img, y + 80, &format!("entre {lo:.0} y {hi:.0}"), dim, 2);
                y += 120;
            }
            if let Some(key) = &s.key {
                paragraph(img, y, &format!("en {key}, sobre todo"), dim, 2, 2);
            }
        }
        Card::Day => {
            if let Some((day, n)) = &s.best_day {
                centered(img, 170, "Tu día con", white, 2);
                centered(img, 198, "más música", white, 2);
                let y = paragraph(img, 250, &pretty_date(day), color, 3, 3);
                centered(img, y + 30, &count(*n), white, 6);
                centered(img, y + 100, &plural(*n, "canción", "canciones"), dim, 2);
            }
        }
        Card::Outro => {
            centered(img, 230, "Sigue sonando", color, 3);
            paragraph(img, 290, "nos vemos en la próxima canción", white, 2, 2);
            centered(img, 520, "DiskTUI", color, 4);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn summary() -> Summary {
        Summary {
            songs: 42,
            distinct: 30,
            favorites: 3,
            artists: vec![("Soda Stereo".into(), 9), ("Mon Laferte".into(), 5), ("Los Bunkers".into(), 2)],
            moods: Mood::ALL.into_iter().map(|m| (m, if m == Mood::Nostalgic { 20 } else { 5 })).collect(),
            bpm: Some((112.0, 70.0, 168.0)),
            key: Some("La menor".into()),
            top_song: Some(("De música ligera".into(), "Soda Stereo".into(), 6)),
            best_day: Some(("2026-11-14".into(), 12)),
        }
    }

    #[test]
    fn every_card_with_something_to_tell_is_there() {
        let s = summary();
        assert_eq!(cards(&s), vec![Card::Title, Card::Songs, Card::Artists, Card::Moods, Card::TopSong, Card::Day, Card::Outro]);
        assert_eq!(look(Card::Moods, &s).1, Mood::Nostalgic);
        // Sin artistas ni repeticiones ni tempo: solo lo que hay.
        let thin = Summary { songs: 1, distinct: 1, moods: vec![(Mood::Sad, 1)], best_day: Some(("2026-11-14".into(), 1)), ..Summary::default() };
        assert_eq!(cards(&thin), vec![Card::Title, Card::Songs, Card::Moods, Card::Day, Card::Outro]);
    }

    /// Para mirarlo: `cargo test --release wrapped_preview -- --ignored` deja el GIF en la
    /// carpeta temporal.
    #[test]
    #[ignore]
    fn wrapped_preview() {
        let frames = frames(&summary(), Period::Month).into_iter().map(|f| image::DynamicImage::ImageRgb8(f).into_rgba8()).collect();
        let path = std::env::temp_dir().join("disktui-wrapped.gif");
        crate::postcard::encode_gif_at(frames, &path, GIF_PACE.fps).unwrap();
        eprintln!("{}", path.display());
        if let Some(tool) = crate::video::ffmpeg() {
            let path = std::env::temp_dir().join("disktui-wrapped.mp4");
            let encoder = crate::video::Encoder::start(tool, (360, 640), VIDEO_PACE.fps, crate::video::STORY).unwrap();
            render(&summary(), Period::Month, &VIDEO_PACE, |frame| encoder.frame(&frame));
            encoder.finish(None, &path).unwrap();
            eprintln!("{}", path.display());
        }
    }

    #[test]
    fn frames_are_vertical_and_change_from_card_to_card() {
        let s = summary();
        let frames = frames(&s, Period::Month);
        let per_card = GIF_PACE.card_frames;
        assert_eq!(frames.len(), cards(&s).len() * per_card);
        assert!(frames.iter().all(|f| f.dimensions() == (360, 640)));
        // La rayita de la historia avanza.
        let lit = |f: &RgbImage| (0..360).filter(|&x| f.get_pixel(x, 11).0[0] > 200).count();
        assert!(lit(&frames[per_card * 3]) > lit(&frames[per_card]));
        // Dos tarjetas distintas no se ven iguales.
        assert_ne!(frames[per_card - 1], frames[2 * per_card - 1]);
    }

    #[test]
    fn the_video_takes_its_time_on_each_card() {
        // En video, cada tarjeta dura dos segundos y medio (a 24 cuadros por segundo), y
        // los números terminan de contar antes de que se vaya.
        let s = Summary { songs: 3, distinct: 3, moods: vec![(Mood::Happy, 3)], ..Summary::default() };
        let mut count = 0;
        let mut last = None;
        render(&s, Period::Week, &VIDEO_PACE, |frame| {
            count += 1;
            last = Some(frame);
        });
        assert_eq!(count, cards(&s).len() * VIDEO_PACE.card_frames);
        assert_eq!(VIDEO_PACE.card_frames as f32 / VIDEO_PACE.fps, 2.5);
        assert_eq!(last.unwrap().dimensions(), (360, 640));
    }
}

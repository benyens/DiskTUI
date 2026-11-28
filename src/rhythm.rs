//! Minijuego de ritmo (tecla `j`): flechas que caen al compás de la canción.
//!
//! Cuatro carriles, ← ↓ ↑ →. Las notas salen del pulso que el análisis ya predice: se sabe
//! el tempo y en qué parte del pulso vamos, así que se puede poner una nota en cada golpe
//! que viene, con un par de segundos de anticipación para que bajen por la pantalla. Hay que
//! apretar la flecha justo cuando la nota llega a la línea. Más notas cuando la canción es
//! intensa, menos en la calma, y dobles en el clímax.
//!
//! Puntaje con combo, precisión, y el récord de cada canción guardado en `puntajes.tsv`.
//! Mientras se juega, las flechas son del juego (no adelantan la canción) y `Esc` sale del
//! juego, no del programa. `[` y `]` corren la sincronía si las notas se sienten adelantadas
//! o atrasadas (por la demora del audio).

use std::collections::BTreeMap;
use std::path::PathBuf;

use crossterm::event::KeyCode;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Modifier;
use ratatui::text::Span;

use crate::analysis::Bands;
use crate::canvas::Canvas;
use crate::color::{ColorMode, Rgb};
use crate::palette::Palette;

/// Segundos que tarda una nota desde que aparece arriba hasta la línea.
pub const LEAD: f32 = 1.8;
/// Ventanas de acierto, en segundos a cada lado del golpe.
const PERFECT: f32 = 0.05;
const GOOD: f32 = 0.10;
const OK: f32 = 0.16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Judge {
    Perfect,
    Good,
    Ok,
    Miss,
}

impl Judge {
    fn points(self) -> u32 {
        match self {
            Judge::Perfect => 300,
            Judge::Good => 200,
            Judge::Ok => 100,
            Judge::Miss => 0,
        }
    }

    fn word(self) -> &'static str {
        match self {
            Judge::Perfect => "¡perfecto!",
            Judge::Good => "¡bien!",
            Judge::Ok => "justo",
            Judge::Miss => "se pasó",
        }
    }

    /// Cuánto vale para la precisión.
    fn weight(self) -> f32 {
        match self {
            Judge::Perfect => 1.0,
            Judge::Good => 0.7,
            Judge::Ok => 0.4,
            Judge::Miss => 0.0,
        }
    }
}

/// El carril de una tecla: ← ↓ ↑ →.
pub fn lane_of(code: KeyCode) -> Option<usize> {
    match code {
        KeyCode::Left => Some(0),
        KeyCode::Down => Some(1),
        KeyCode::Up => Some(2),
        KeyCode::Right => Some(3),
        _ => None,
    }
}

struct Note {
    /// Cuándo hay que apretar, en el reloj del juego.
    time: f32,
    lane: usize,
    judge: Option<Judge>,
}

struct Spark {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    age: f32,
    lane: usize,
}

pub struct Rhythm {
    /// Reloj del juego: avanza solo mientras suena la música.
    pub time: f32,
    notes: Vec<Note>,
    /// Hasta qué golpe ya hay notas puestas.
    scheduled: f32,
    beats: u32,
    last_lane: usize,
    pub score: u32,
    pub combo: u32,
    pub best_combo: u32,
    counts: [u32; 4],
    feedback: Option<(Judge, f32)>,
    flashes: [f32; 4],
    sparks: Vec<Spark>,
    /// Destello del clímax: mientras dura, hay notas dobles.
    fever: f32,
    /// Corrección de sincronía en segundos (positivo: las notas se juzgan más tarde).
    pub offset: f32,
    /// La canción que se está jugando, y su récord.
    song: (String, String),
    pub record: u32,
    /// Resumen de la canción anterior, por unos segundos.
    summary: Option<(String, f32)>,
    seed: u32,
}

fn hash(a: u32, b: u32) -> f32 {
    let mut h = a.wrapping_mul(0x9E37_79B1).wrapping_add(b.wrapping_mul(0x85EB_CA77)).wrapping_add(0x68E3_1DA4);
    h ^= h >> 16;
    h = h.wrapping_mul(0x85EB_CA6B);
    h ^= h >> 13;
    h = h.wrapping_mul(0xC2B2_AE35);
    h ^= h >> 16;
    h as f32 / u32::MAX as f32
}

impl Rhythm {
    pub fn new(seed: u32, offset: f32) -> Self {
        Rhythm {
            time: 0.0,
            notes: Vec::new(),
            scheduled: 0.0,
            beats: 0,
            last_lane: 0,
            score: 0,
            combo: 0,
            best_combo: 0,
            counts: [0; 4],
            feedback: None,
            flashes: [0.0; 4],
            sparks: Vec::new(),
            fever: 0.0,
            offset,
            song: (String::new(), String::new()),
            record: 0,
            summary: None,
            seed,
        }
    }

    /// Precisión de lo jugado, 0..1 (1 si todavía no hay notas).
    pub fn accuracy(&self) -> f32 {
        let total: u32 = self.counts.iter().sum();
        if total == 0 {
            return 1.0;
        }
        let w = self.counts[0] as f32 * Judge::Perfect.weight() + self.counts[1] as f32 * Judge::Good.weight() + self.counts[2] as f32 * Judge::Ok.weight();
        w / total as f32
    }

    /// Sigue a la canción que suena: al cambiar, guarda el récord de la anterior, deja su
    /// resumen a la vista y empieza de cero.
    pub fn follow(&mut self, artist: &str, title: &str, scores: &mut Scores) {
        if self.song.0 == artist && self.song.1 == title {
            return;
        }
        let played: u32 = self.counts.iter().sum();
        if played >= 8 && !self.song.1.is_empty() {
            let new_record = self.score > self.record;
            if new_record {
                scores.set(&self.song.0, &self.song.1, self.score);
                let _ = scores.save();
            }
            let mark = if new_record { " · ¡récord!" } else { "" };
            self.summary = Some((format!("{}: {} pts · {:.0}% · combo {}{mark}", self.song.1, thousands(self.score), self.accuracy() * 100.0, self.best_combo), 0.0));
        }
        self.song = (artist.to_string(), title.to_string());
        self.record = scores.get(artist, title).unwrap_or(0);
        self.notes.clear();
        self.score = 0;
        self.combo = 0;
        self.best_combo = 0;
        self.counts = [0; 4];
        self.scheduled = self.time;
        self.feedback = None;
    }

    /// Avanza el reloj y pone notas en los golpes que vienen.
    pub fn update(&mut self, dt: f32, bands: &Bands, playing: bool) {
        for f in &mut self.flashes {
            *f *= (-dt / 0.12).exp();
        }
        for s in &mut self.sparks {
            s.age += dt;
            s.x += s.vx * dt;
            s.y += s.vy * dt;
            s.vy += dt * 0.6;
        }
        self.sparks.retain(|s| s.age < 0.45);
        if let Some((_, age)) = &mut self.feedback {
            *age += dt;
        }
        if let Some((_, age)) = &mut self.summary {
            *age += dt;
            if *age > 6.0 {
                self.summary = None;
            }
        }
        if !playing {
            return;
        }
        self.time += dt;
        self.fever = (self.fever - dt / 8.0).max(0.0);
        if bands.climax {
            self.fever = 1.0;
        }
        let song = bands.song;
        if song.bpm > 0.0 && song.tempo_confidence > 0.15 {
            // Con tempos muy rápidos, una nota cada dos pulsos: si no, no hay dedos.
            let period = 60.0 / song.bpm * if song.bpm > 160.0 { 2.0 } else { 1.0 };
            let next = self.time + (1.0 - bands.beat_phase.clamp(0.0, 1.0)) * 60.0 / song.bpm;
            let mut k = 0;
            loop {
                let at = next + k as f32 * period;
                if at > self.time + LEAD {
                    break;
                }
                if at > self.scheduled + period * 0.6 {
                    self.place(at, period, bands.intensity);
                    self.scheduled = at;
                }
                k += 1;
            }
        }
        // Las que pasaron de largo.
        let now = self.time;
        let mut missed = 0;
        for n in &mut self.notes {
            if n.judge.is_none() && n.time < now - OK {
                n.judge = Some(Judge::Miss);
                missed += 1;
            }
        }
        if missed > 0 {
            self.counts[3] += missed;
            self.combo = 0;
            self.feedback = Some((Judge::Miss, 0.0));
        }
        self.notes.retain(|n| n.time > now - 0.6);
    }

    /// Pone las notas de un golpe: una, a veces otra a medio pulso si la canción va
    /// intensa, a veces doble en el clímax, y a veces ninguna en la calma.
    fn place(&mut self, at: f32, period: f32, intensity: f32) {
        self.beats += 1;
        let b = self.beats;
        if intensity < 0.3 && b % 2 == 1 {
            return;
        }
        let lane = self.pick_lane(b);
        self.notes.push(Note { time: at, lane, judge: None });
        if self.fever > 0.0 && hash(self.seed ^ b, 7) < 0.35 {
            let other = (lane + 1 + (hash(self.seed, b) * 3.0) as usize) % 4;
            self.notes.push(Note { time: at, lane: other, judge: None });
        }
        if intensity > 0.7 && hash(self.seed ^ b, 3) < 0.4 {
            let lane = self.pick_lane(b.wrapping_mul(31));
            self.notes.push(Note { time: at + period / 2.0, lane, judge: None });
        }
    }

    /// Un carril al azar, sin repetir mucho el mismo.
    fn pick_lane(&mut self, salt: u32) -> usize {
        let mut lane = (hash(self.seed, salt) * 4.0) as usize % 4;
        if lane == self.last_lane && hash(salt, self.seed) < 0.6 {
            lane = (lane + 1 + (hash(salt, 5) * 3.0) as usize) % 4;
        }
        self.last_lane = lane;
        lane
    }

    /// Se apretó la flecha de `lane` en el instante `at` del reloj del juego.
    pub fn press(&mut self, lane: usize, at: f32) -> Option<Judge> {
        let at = at - self.offset;
        self.flashes[lane.min(3)] = 1.0;
        let best = self
            .notes
            .iter_mut()
            .filter(|n| n.lane == lane && n.judge.is_none() && (n.time - at).abs() <= OK)
            .min_by(|a, b| (a.time - at).abs().total_cmp(&(b.time - at).abs()))?;
        let off = (best.time - at).abs();
        let judge = if off <= PERFECT {
            Judge::Perfect
        } else if off <= GOOD {
            Judge::Good
        } else {
            Judge::Ok
        };
        best.judge = Some(judge);
        self.combo += 1;
        self.best_combo = self.best_combo.max(self.combo);
        let multiplier = 1 + (self.combo / 10).min(3);
        self.score += judge.points() * multiplier;
        self.counts[match judge {
            Judge::Perfect => 0,
            Judge::Good => 1,
            _ => 2,
        }] += 1;
        self.feedback = Some((judge, 0.0));
        for i in 0..10 {
            let a = i as f32 / 10.0 * std::f32::consts::TAU;
            self.sparks.push(Spark { x: 0.0, y: 0.0, vx: a.cos() * 0.6, vy: a.sin() * 0.6 - 0.2, age: 0.0, lane });
        }
        Some(judge)
    }

    /// Dónde va la cancha, en píxeles del lienzo: (x de inicio, ancho de carril, separación).
    fn layout(w: usize) -> (usize, usize, usize) {
        let lane_w = (w / 12).clamp(7, 11);
        let gap = 1;
        let total = lane_w * 4 + gap * 3;
        (w.saturating_sub(total) / 2, lane_w, gap)
    }

    fn lane_color(lane: usize, pal: &Palette) -> Rgb {
        let base = [Rgb(1.0, 0.45, 0.70), Rgb(0.30, 0.85, 1.0), Rgb(0.45, 0.95, 0.50), Rgb(1.0, 0.85, 0.30)][lane.min(3)];
        base.mix(pal.petal, 0.15)
    }

    /// Dibuja la cancha, las flechas y los destellos sobre la escena.
    pub fn draw(&self, canvas: &mut Canvas, pal: &Palette) {
        let (w, h) = (canvas.w, canvas.px_h());
        let (x0, lane_w, gap) = Self::layout(w);
        if w < lane_w * 4 + 3 || h < 16 {
            return;
        }
        let hit_y = h as f32 * 0.82;
        let top = 2.0;
        let k = (lane_w / 7).max(1);
        let size = 7 * k;
        // Fondo de la cancha: la escena se ve, pero oscurecida; las rendijas entre carriles
        // un poco menos, para que se noten como separación.
        let field = lane_w * 4 + gap * 3;
        for x in x0..x0 + field {
            let between = (x - x0) % (lane_w + gap) >= lane_w;
            for y in 0..h as i32 {
                canvas.paint(x as i32, y, Rgb(0.0, 0.0, 0.0), if between { 0.4 } else { 0.55 });
            }
        }
        for lane in 0..4 {
            let lx = x0 + lane * (lane_w + gap);
            if self.flashes[lane] > 0.02 {
                let c = Self::lane_color(lane, pal);
                for y in (hit_y as i32 - size as i32 * 2)..(hit_y as i32 + size as i32) {
                    for x in lx..lx + lane_w {
                        canvas.paint(x as i32, y, c, 0.18 * self.flashes[lane]);
                    }
                }
            }
        }
        // Receptores: las flechas en la línea, rellenas en oscuro y con el borde encendido.
        for lane in 0..4 {
            let lx = x0 + lane * (lane_w + gap) + (lane_w - size) / 2;
            let color = Self::lane_color(lane, pal);
            let (x, y) = (lx as i32, hit_y as i32 - size as i32 / 2);
            draw_arrow(canvas, x, y, k, lane, color.scale(0.18 + 0.5 * self.flashes[lane]), false);
            draw_arrow(canvas, x, y, k, lane, color.scale(0.55 + 0.45 * self.flashes[lane]), true);
        }
        // Las notas que vienen bajando (y las que se pasaron, en gris).
        for n in &self.notes {
            let ahead = n.time - self.time;
            if ahead > LEAD {
                continue;
            }
            if matches!(n.judge, Some(Judge::Perfect | Judge::Good | Judge::Ok)) {
                continue;
            }
            let y = hit_y - ahead / LEAD * (hit_y - top);
            let lx = x0 + n.lane * (lane_w + gap) + (lane_w - size) / 2;
            let c = match n.judge {
                Some(Judge::Miss) => Rgb(0.35, 0.35, 0.38),
                _ => Self::lane_color(n.lane, pal),
            };
            draw_arrow(canvas, lx as i32, y as i32 - size as i32 / 2, k, n.lane, c, false);
        }
        // Chispas de los aciertos.
        for s in &self.sparks {
            let cx = (x0 + s.lane * (lane_w + gap) + lane_w / 2) as f32;
            let a = 1.0 - s.age / 0.45;
            let c = Self::lane_color(s.lane, pal).add(Rgb::WHITE, 0.4);
            canvas.paint((cx + s.x * lane_w as f32 * 2.0) as i32, (hit_y + s.y * lane_w as f32 * 2.0) as i32, c, a);
        }
    }

    /// Los textos: puntaje y combo arriba de la cancha, la calificación sobre la línea, y el
    /// resumen de la canción anterior. `area` es la misma zona donde se dibujó el lienzo.
    pub fn draw_text(&self, buf: &mut Buffer, area: Rect, pal: &Palette, mode: ColorMode, waiting: bool) {
        let (x0, lane_w, gap) = Self::layout(area.width as usize);
        let field_w = (lane_w * 4 + gap * 3) as u16;
        let fx = area.x + x0 as u16;
        let bright = Rgb(0.95, 0.95, 0.95);
        let dim = Rgb(0.6, 0.6, 0.65);
        let center = |text: &str| fx + field_w.saturating_sub(Span::raw(text).width() as u16) / 2;
        let score = format!("{} pts", thousands(self.score));
        put(buf, area, mode, center(&score), area.y, &score, bright, true);
        let mut info = format!("combo {}  ·  {:.0}%", self.combo, self.accuracy() * 100.0);
        if self.record > 0 {
            info.push_str(&format!("  ·  récord {}", thousands(self.record)));
        }
        put(buf, area, mode, center(&info), area.y + 1, &info, dim, false);
        let hit_row = (area.height as f32 * 0.82) as u16;
        if waiting {
            let text = "esperando el pulso…";
            put(buf, area, mode, center(text), area.y + hit_row / 2, text, dim, false);
        }
        if let Some((judge, age)) = self.feedback
            && age < 0.6
        {
            let c = match judge {
                Judge::Perfect => pal.petal.mix(Rgb::WHITE, 0.4),
                Judge::Good => Rgb(0.5, 0.9, 1.0),
                Judge::Ok => Rgb(0.9, 0.9, 0.6),
                Judge::Miss => Rgb(0.6, 0.6, 0.6),
            };
            let mut word = judge.word().to_string();
            if self.combo >= 5 && judge != Judge::Miss {
                word.push_str(&format!("  ×{}", self.combo));
            }
            let row = area.y + hit_row.saturating_sub(4);
            put(buf, area, mode, center(&word), row, &word, c, true);
        }
        let mut row = area.y + area.height.saturating_sub(2);
        if self.offset.abs() > 0.001 {
            let text = format!("sincronía {:+.0} ms  ([ ])", self.offset * 1000.0);
            put(buf, area, mode, center(&text), row, &text, dim, false);
            row = row.saturating_sub(1);
        }
        if let Some((text, _)) = &self.summary {
            put(buf, area, mode, center(text), row, text, pal.accent.mix(Rgb::WHITE, 0.4), false);
        }
    }
}

/// Una flecha de 7×7 píxeles (por `k`), apuntando según el carril: ← ↓ ↑ →.
fn draw_arrow(canvas: &mut Canvas, x: i32, y: i32, k: usize, lane: usize, c: Rgb, hollow: bool) {
    const UP: [&str; 7] = ["...#...", "..###..", ".#####.", "#######", "..###..", "..###..", "..###.."];
    let on = |r: usize, col: usize| UP[r].as_bytes()[col] == b'#';
    for r in 0..7 {
        for col in 0..7 {
            // Se gira la flecha de arriba según el carril.
            let (sr, sc) = match lane {
                0 => (col, r),
                1 => (6 - r, col),
                2 => (r, col),
                _ => (6 - col, r),
            };
            if !on(sr, sc) {
                continue;
            }
            if hollow {
                // Solo el borde: un píxel con algún vecino vacío.
                let inside = [(0i32, 1i32), (0, -1), (1, 0), (-1, 0)].iter().all(|(dr, dc)| {
                    let (nr, nc) = (r as i32 + dr, col as i32 + dc);
                    if !(0..7).contains(&nr) || !(0..7).contains(&nc) {
                        return false;
                    }
                    let (nsr, nsc) = match lane {
                        0 => (nc as usize, nr as usize),
                        1 => (6 - nr as usize, nc as usize),
                        2 => (nr as usize, nc as usize),
                        _ => (6 - nc as usize, nr as usize),
                    };
                    on(nsr, nsc)
                });
                if inside {
                    continue;
                }
            }
            for dy in 0..k {
                for dx in 0..k {
                    let shade = if hollow { c } else { c.scale(0.8 + 0.2 * (1.0 - r as f32 / 6.0)) };
                    canvas.solid(x + (col * k + dx) as i32, y + (r * k + dy) as i32, shade);
                }
            }
        }
    }
}

/// 12345 → "12.345".
fn thousands(n: u32) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push('.');
        }
        out.push(c);
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn put(buf: &mut Buffer, clip: Rect, mode: ColorMode, x: u16, y: u16, text: &str, fg: Rgb, bold: bool) {
    let mut col = x;
    for ch in text.chars() {
        let width = Span::raw(ch.to_string()).width().max(1) as u16;
        if col + width > clip.right() || y >= clip.bottom() || col < clip.x {
            break;
        }
        let cell = &mut buf[(col, y)];
        cell.set_char(ch);
        cell.fg = mode.color(fg);
        if bold {
            cell.modifier.insert(Modifier::BOLD);
        }
        col += width;
    }
}

/// Récords por canción, en `puntajes.tsv`: artista, título y puntaje.
#[derive(Default, Debug, PartialEq)]
pub struct Scores {
    best: BTreeMap<(String, String), u32>,
}

fn clean(text: &str) -> String {
    text.replace(['\t', '\n', '\r'], " ").trim().to_string()
}

impl Scores {
    fn path() -> Option<PathBuf> {
        Some(crate::paths::data_dir()?.join("puntajes.tsv"))
    }

    pub fn parse(text: &str) -> Self {
        let best = text
            .lines()
            .filter_map(|line| {
                let mut p = line.split('\t');
                let (artist, title, score) = (p.next()?, p.next()?, p.next()?.trim().parse().ok()?);
                Some(((clean(artist), clean(title)), score))
            })
            .collect();
        Scores { best }
    }

    pub fn load() -> Self {
        Self::path().and_then(|p| std::fs::read_to_string(p).ok()).map(|t| Self::parse(&t)).unwrap_or_default()
    }

    pub fn get(&self, artist: &str, title: &str) -> Option<u32> {
        self.best.get(&(clean(artist), clean(title))).copied()
    }

    pub fn set(&mut self, artist: &str, title: &str, score: u32) {
        self.best.insert((clean(artist), clean(title)), score);
    }

    fn to_text(&self) -> String {
        self.best.iter().map(|((a, t), s)| format!("{a}\t{t}\t{s}\n")).collect()
    }

    pub fn save(&self) -> std::io::Result<()> {
        let Some(file) = Self::path() else { return Ok(()) };
        if let Some(dir) = file.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(file, self.to_text())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::Song;

    fn bands(phase: f32, bpm: f32, intensity: f32) -> Bands {
        Bands { beat_phase: phase, intensity, song: Song { bpm, tempo_confidence: 0.9, ..Song::default() }, ..Bands::default() }
    }

    /// Simula `seconds` de una canción a `bpm`, con la fase que daría el análisis.
    fn play(r: &mut Rhythm, bpm: f32, intensity: f32, seconds: f32) {
        let period = 60.0 / bpm;
        for _ in 0..(seconds * 60.0) as usize {
            // La fase que entrega el análisis es la del instante del cuadro (ya avanzado).
            let phase = ((r.time + 1.0 / 60.0) / period).fract();
            r.update(1.0 / 60.0, &bands(phase, bpm, intensity), true);
        }
    }

    #[test]
    fn notes_land_on_the_beats_ahead() {
        let mut r = Rhythm::new(1, 0.0);
        play(&mut r, 120.0, 0.5, 1.0);
        assert!(!r.notes.is_empty());
        for n in &r.notes {
            // Cada nota cae en un múltiplo del pulso (0,5 s a 120 BPM).
            let beats = n.time / 0.5;
            assert!((beats - beats.round()).abs() < 0.03, "{}", n.time);
            assert!(n.time <= r.time + LEAD + 0.01);
        }
    }

    #[test]
    fn hitting_on_time_scores_and_builds_combo() {
        let mut r = Rhythm::new(2, 0.0);
        play(&mut r, 120.0, 0.5, 0.5);
        for _ in 0..12 {
            // Esperar a la próxima nota y apretar justo.
            let (time, lane) = {
                let n = r.notes.iter().filter(|n| n.judge.is_none()).min_by(|a, b| a.time.total_cmp(&b.time)).unwrap();
                (n.time, n.lane)
            };
            while r.time < time - 1.0 / 120.0 {
                play(&mut r, 120.0, 0.5, 1.0 / 60.0);
            }
            assert_eq!(r.press(lane, time + 0.01), Some(Judge::Perfect));
        }
        assert_eq!(r.combo, 12);
        assert!(r.score > 12 * 300, "con combo vale más: {}", r.score);
        assert!((r.accuracy() - 1.0).abs() < 1e-5);
    }

    #[test]
    fn misses_break_the_combo_and_wrong_lanes_do_nothing() {
        let mut r = Rhythm::new(3, 0.0);
        play(&mut r, 100.0, 0.5, 0.5);
        let n = r.notes.iter().filter(|n| n.judge.is_none()).min_by(|a, b| a.time.total_cmp(&b.time)).map(|n| (n.time, n.lane)).unwrap();
        r.combo = 7;
        // La flecha equivocada no cuenta (y la nota igual se pierde).
        assert_eq!(r.press((n.1 + 1) % 4, n.0), None);
        play(&mut r, 100.0, 0.5, 4.0);
        assert_eq!(r.combo, 0);
        assert!(r.counts[3] > 0);
        assert!(r.accuracy() < 0.5);
    }

    #[test]
    fn calm_songs_have_fewer_notes_than_intense_ones() {
        let count = |intensity: f32| {
            let mut r = Rhythm::new(4, 0.0);
            play(&mut r, 120.0, intensity, 20.0);
            r.counts.iter().sum::<u32>()
        };
        let (calm, wild) = (count(0.1), count(0.9));
        assert!(wild as f32 > calm as f32 * 1.6, "{calm} {wild}");
    }

    #[test]
    fn no_tempo_no_notes_and_pause_freezes() {
        let mut r = Rhythm::new(5, 0.0);
        for _ in 0..120 {
            r.update(1.0 / 60.0, &bands(0.3, 0.0, 0.5), true);
        }
        assert!(r.notes.is_empty());
        let t = r.time;
        r.update(0.5, &bands(0.3, 120.0, 0.5), false);
        assert_eq!(r.time, t);
    }

    #[test]
    fn a_new_song_keeps_the_record_and_shows_a_summary() {
        let mut scores = Scores::default();
        let mut r = Rhythm::new(6, 0.0);
        r.follow("A", "Uno", &mut scores);
        r.score = 5000;
        r.counts = [8, 2, 0, 0];
        r.best_combo = 10;
        r.follow("B", "Dos", &mut scores);
        assert_eq!(scores.get("A", "Uno"), Some(5000));
        assert_eq!(r.score, 0);
        assert!(r.summary.as_ref().unwrap().0.contains("récord"));
        // Volver a la primera trae su récord.
        r.follow("A", "Uno", &mut scores);
        assert_eq!(r.record, 5000);
        let back = Scores::parse(&scores.to_text());
        assert_eq!(back, scores);
    }

    #[test]
    fn the_offset_moves_the_judgement() {
        let mut r = Rhythm::new(7, 0.08);
        r.notes.push(Note { time: 10.0, lane: 2, judge: None });
        // Con 80 ms de corrección, apretar a 10,08 es justo a tiempo.
        assert_eq!(r.press(2, 10.08), Some(Judge::Perfect));
    }

    #[test]
    fn numbers_read_well_and_drawing_never_panics() {
        assert_eq!(thousands(0), "0");
        assert_eq!(thousands(1234567), "1.234.567");
        let mut r = Rhythm::new(8, 0.02);
        play(&mut r, 128.0, 0.8, 3.0);
        r.press(0, r.time);
        for (w, h) in [(1, 1), (20, 6), (40, 12), (120, 36), (220, 60)] {
            let mut canvas = Canvas::new(w, h);
            r.draw(&mut canvas, &Palette::default());
            let area = Rect::new(0, 0, w as u16, h as u16);
            let mut buf = Buffer::empty(area);
            r.draw_text(&mut buf, area, &Palette::default(), ColorMode::True, true);
        }
    }
}

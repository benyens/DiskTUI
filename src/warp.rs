//! Escena "hiperespacio": viajando por el espacio a toda velocidad, desde la cabina.
//!
//! Las estrellas vienen desde el centro y se estiran en rayas: más largas mientras más
//! rápido, y la velocidad la ponen el tempo y la intensidad. En cada golpe de bombo un
//! empujón; en cada pulso, un anillo de luz que viene hacia la nave. En el clímax, el
//! salto: un destello blanco, rayas larguísimas y el túnel cambia de color. Abajo, el
//! tablero con luces que siguen a graves, medios y agudos; la vista gira de a poco.
//!
//! Cada estrella es un punto en 3D (x, y, distancia). En pantalla está en
//! `centro + (x, y) / distancia × foco`: al acercarse se abre hacia los bordes. La raya va
//! desde donde estaba hace un instante hasta donde está ahora.
//!
//! Con el pase de pixel art (método pixelcore): todo el cuadro a escalones fijos de color.

use crate::analysis::Bands;
use crate::canvas::Canvas;
use crate::color::Rgb;
use crate::palette::Palette;
use crate::plant::Rng;
use crate::scene::{Frame, Scene};
use crate::scenery::Scenery;

const STARS: usize = 170;
const MAX_RINGS: usize = 6;

struct Star {
    x: f32,
    y: f32,
    /// Distancia: 1 lejos, cerca de 0 pegada a la nave.
    z: f32,
    /// Matiz propio (azulada, blanca, rosada).
    tint: f32,
}

pub struct Warp {
    pub scenery: Scenery,
    rng: Rng,
    time: f32,
    bands: Bands,
    stars: Vec<Star>,
    /// Velocidad suavizada, en distancias por segundo.
    speed: f32,
    /// Empujón del bombo y destello del salto.
    boost: f32,
    jump: f32,
    /// Anillos: su distancia.
    rings: Vec<f32>,
    /// Color del túnel: cambia en cada sección y en cada salto.
    hue: f32,
    hue_target: f32,
    roll: f32,
    lights: [f32; 3],
}

impl Warp {
    pub fn new(seed: u64) -> Self {
        let mut scenery = Scenery::new(seed ^ 0x3A49_0001);
        scenery.bare = true;
        let mut rng = Rng::new(seed ^ 0x3A49_5EED);
        let mut stars = Vec::with_capacity(STARS);
        for _ in 0..STARS {
            let (x, y) = Self::direction(&mut rng);
            let (z, tint) = (rng.range(0.05, 1.0), rng.next());
            stars.push(Star { x, y, z, tint });
        }
        Warp { scenery, rng, time: 0.0, bands: Bands::default(), stars, speed: 0.3, boost: 0.0, jump: 0.0, rings: Vec::new(), hue: 0.0, hue_target: 0.0, roll: 0.0, lights: [0.0; 3] }
    }

    /// Una dirección al azar, sin caer justo al centro (ahí no se vería moverse).
    fn direction(rng: &mut Rng) -> (f32, f32) {
        loop {
            let (x, y) = (rng.range(-1.0, 1.0), rng.range(-1.0, 1.0));
            let r = x * x + y * y;
            if r > 0.02 && r < 1.0 {
                return (x, y);
            }
        }
    }

    fn advance(&mut self, f: &Frame) {
        let (dt, b) = (f.dt, f.bands);
        self.time += dt;
        self.bands = *b;
        let tempo = if b.song.bpm > 0.0 { (b.song.bpm / 120.0).clamp(0.6, 1.6) } else { 1.0 };
        let target = if f.playing { tempo * (0.25 + 0.9 * b.intensity.min(1.0)) } else { 0.04 };
        self.speed += (target - self.speed) * (1.0 - (-dt / 1.2).exp());
        self.boost *= (-dt / 0.35).exp();
        self.jump *= (-dt / 0.9).exp();
        if f.playing {
            if b.kick {
                self.boost = self.boost.max(0.6);
            }
            if b.beat && self.rings.len() < MAX_RINGS {
                self.rings.push(1.0);
            }
            if b.section {
                self.hue_target = (self.hue_target + 0.33) % 1.0;
            }
            if b.climax {
                self.jump = 1.0;
                self.boost = 1.0;
                self.hue_target = (self.hue_target + 0.5) % 1.0;
            }
        }
        let d = (self.hue_target - self.hue + 1.5) % 1.0 - 0.5;
        self.hue = (self.hue + d * (1.0 - (-dt / 1.5).exp()) + 1.0) % 1.0;
        let pace = self.speed * (1.0 + 2.0 * self.boost + 4.0 * self.jump);
        for s in &mut self.stars {
            s.z -= pace * dt;
            if s.z < 0.03 {
                let (x, y) = Self::direction(&mut self.rng);
                *s = Star { x, y, z: 1.0, tint: s.tint };
            }
        }
        for r in &mut self.rings {
            *r -= pace * dt * 0.8;
        }
        self.rings.retain(|r| *r > 0.05);
        self.roll += dt * (0.03 + 0.05 * b.pan);
        for (light, level) in self.lights.iter_mut().zip([b.bass, b.mid, b.treble]) {
            *light += (level.min(1.0) - *light) * (1.0 - (-dt / 0.08).exp());
        }
        self.scenery.update(dt, b, f.progress, f.playing, 1.0, &[]);
    }

    /// Color del túnel según el matiz: azul, violeta, rosado, turquesa…
    fn tunnel(&self, pal: &Palette) -> Rgb {
        let stops = [Rgb(0.35, 0.55, 1.0), Rgb(0.70, 0.40, 1.0), Rgb(1.0, 0.40, 0.70), Rgb(0.30, 0.95, 0.85)];
        let x = self.hue * stops.len() as f32;
        let (i, k) = (x as usize % stops.len(), x.fract());
        stops[i].mix(stops[(i + 1) % stops.len()], k).mix(pal.accent, 0.15)
    }
}

impl Scene for Warp {
    fn update(&mut self, frame: &Frame, _w: usize, _h: usize) {
        self.advance(frame);
    }

    fn draw(&self, canvas: &mut Canvas, pal: &Palette) {
        let (w, h) = (canvas.w as f32, canvas.px_h() as f32);
        if w < 2.0 || h < 2.0 {
            return;
        }
        let (cx, cy) = (w / 2.0, h * 0.44);
        let focus = h * 0.42;
        let tunnel = self.tunnel(pal);
        // Fondo: casi negro, con un resplandor del túnel al centro.
        let jump = self.jump;
        let level = self.bands.level.min(1.0);
        canvas.clear(|x, y| {
            let (dx, dy) = ((x as f32 - cx) / w, (y as f32 - cy) / h);
            let r = (dx * dx * 2.0 + dy * dy * 2.0).sqrt();
            let core = (1.0 - r * 2.2).max(0.0).powi(2);
            Rgb(0.01, 0.01, 0.03).add(tunnel, 0.25 * core * (0.7 + 0.3 * level)).mix(Rgb::WHITE, 0.6 * jump * jump)
        });
        let (sin, cos) = self.roll.sin_cos();
        let pace = self.speed * (1.0 + 2.0 * self.boost + 4.0 * self.jump);
        // La raya es proporcional a la distancia: así las cercanas no cruzan toda la pantalla.
        let streak = (0.06 + 0.45 * pace).min(1.2);
        let project = |x: f32, y: f32, z: f32| -> (f32, f32) {
            let (rx, ry) = (x * cos - y * sin, x * sin + y * cos);
            (cx + rx / z * focus * 1.9, cy + ry / z * focus)
        };
        // Anillos que vienen hacia la nave.
        for &z in &self.rings {
            let (r_x, r_y) = (0.9 / z * focus * 1.9, 0.9 / z * focus);
            if r_y > h * 1.5 {
                continue;
            }
            let alpha = (1.0 - z).min(z * 3.0).clamp(0.0, 1.0) * 0.35;
            let steps = ((r_x + r_y) * 3.0) as i32;
            for s in 0..steps {
                let a = s as f32 / steps as f32 * std::f32::consts::TAU + self.roll;
                canvas.paint((cx + a.cos() * r_x) as i32, (cy + a.sin() * r_y) as i32, tunnel.add(Rgb::WHITE, 0.2), alpha);
            }
        }
        // Estrellas en rayas: desde donde estaban hace un instante hasta donde están.
        for s in &self.stars {
            let (x1, y1) = project(s.x, s.y, s.z);
            let (x0, y0) = project(s.x, s.y, (s.z * (1.0 + streak)).min(1.2));
            let near = (1.0 - s.z).powi(2);
            let color = Rgb(0.85, 0.92, 1.0).mix(Rgb(1.0, 0.85, 0.95), s.tint * 0.6).mix(tunnel, 0.25).scale(0.6 + 0.5 * near);
            let len = ((x1 - x0).abs() + (y1 - y0).abs()).max(1.0) as i32;
            for k in 0..len {
                let t = k as f32 / len as f32;
                let (x, y) = (x0 + (x1 - x0) * t, y0 + (y1 - y0) * t);
                canvas.paint(x as i32, y as i32, color, 0.15 + 0.75 * t * t);
            }
            // La cabeza de la raya, nítida.
            canvas.paint(x1 as i32, y1 as i32, color.add(Rgb::WHITE, 0.3), 0.6 + 0.4 * near);
        }
        // Cabina: marco arriba, parantes en diagonal y el tablero abajo.
        let dark = Rgb(0.03, 0.03, 0.05);
        let top = (h * 0.04).max(1.0) as i32;
        for y in 0..top {
            for x in 0..canvas.w as i32 {
                canvas.solid(x, y, dark);
            }
        }
        let thick = (w * 0.025).max(2.0);
        for y in 0..h as i32 {
            let k = y as f32 / h;
            let left = w * 0.10 * (1.0 - k);
            for x in 0..(left + thick) as i32 {
                canvas.solid(x, y, dark);
            }
            for x in (w - left - thick) as i32..canvas.w as i32 {
                canvas.solid(x, y, dark);
            }
        }
        let dash = h * 0.80;
        for x in 0..canvas.w as i32 {
            let u = (x as f32 - cx) / (w / 2.0);
            let edge = dash + u * u * h * 0.06;
            for y in edge as i32..h as i32 {
                canvas.solid(x, y, if y == edge as i32 { Rgb(0.12, 0.12, 0.16) } else { dark });
            }
        }
        // Luces del tablero: tres filas que siguen a graves, medios y agudos.
        let colors = [Rgb(1.0, 0.35, 0.35), Rgb(1.0, 0.8, 0.3), Rgb(0.35, 0.9, 1.0)];
        let lights_y = dash + h * 0.07;
        for (row, (&level, color)) in self.lights.iter().zip(colors).enumerate() {
            let n = 12;
            let y = (lights_y + row as f32 * (h * 0.035).max(1.0)) as i32;
            for i in 0..n {
                let on = (i as f32 + 0.5) / n as f32 <= level;
                let x = (cx - n as f32 * 1.5 + i as f32 * 3.0) as i32;
                let c = if on { color } else { color.scale(0.15) };
                canvas.solid(x, y, c);
                canvas.solid(x + 1, y, c);
            }
        }
        // Una lucecita que parpadea al compás en cada costado del tablero.
        let blink = if self.bands.beat_phase < 0.25 { 1.0 } else { 0.2 };
        canvas.solid((w * 0.22) as i32, (lights_y) as i32, Rgb(0.3, 1.0, 0.5).scale(blink));
        canvas.solid((w * 0.78) as i32, (lights_y) as i32, Rgb(0.3, 1.0, 0.5).scale(1.2 - blink));
        // Todo a escalones fijos de color (los glifos y el Braille quedan aparte).
        for c in canvas.pixels_mut() {
            *c = c.posterize();
        }
    }

    fn new_track(&mut self) {
        self.rings.clear();
        self.jump = 0.6;
        self.scenery.fade();
    }

    /// Un click es un empujón: anillo nuevo y acelerón.
    fn poke(&mut self, _x: f32, _y: f32) {
        self.boost = 1.0;
        if self.rings.len() < MAX_RINGS {
            self.rings.push(1.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(s: &mut Warp, bands: &Bands, seconds: f32) {
        for _ in 0..(seconds * 60.0) as usize {
            s.update(&Frame { dt: 1.0 / 60.0, bands, progress: Some(0.5), song_len: 180.0, playing: true }, 120, 34);
        }
    }

    #[test]
    fn faster_when_intense_and_stars_keep_coming() {
        let mut calm = Warp::new(1);
        let mut wild = Warp::new(1);
        run(&mut calm, &Bands::default(), 6.0);
        run(&mut wild, &Bands { intensity: 1.0, ..Bands::default() }, 6.0);
        assert!(wild.speed > calm.speed * 3.0, "{} {}", wild.speed, calm.speed);
        assert_eq!(wild.stars.len(), STARS);
        assert!(wild.stars.iter().all(|s| s.z > 0.0 && s.z <= 1.0));
    }

    #[test]
    fn beats_send_rings_and_the_climax_jumps() {
        let mut s = Warp::new(2);
        run(&mut s, &Bands { beat: true, ..Bands::default() }, 1.0 / 60.0);
        assert_eq!(s.rings.len(), 1);
        run(&mut s, &Bands { climax: true, ..Bands::default() }, 1.0 / 60.0);
        assert!(s.jump > 0.9 && s.boost > 0.9);
        run(&mut s, &Bands::default(), 4.0);
        assert!(s.jump < 0.02);
        // Los anillos llegan y desaparecen.
        assert!(s.rings.is_empty());
    }

    #[test]
    fn draws_at_any_size() {
        let mut s = Warp::new(3);
        let bands = Bands { level: 1.0, bass: 1.0, mid: 0.6, treble: 0.3, intensity: 1.0, kick: true, beat: true, climax: true, section: true, ..Bands::default() };
        run(&mut s, &bands, 1.0);
        s.poke(0.5, 0.5);
        for (w, h) in [(1, 1), (3, 2), (20, 5), (80, 24), (220, 60)] {
            let mut canvas = Canvas::new(w, h);
            s.draw(&mut canvas, &Palette::default());
        }
    }
}

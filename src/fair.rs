//! Escena "feria": una rueda de la fortuna de noche, con sus luces al compás.
//!
//! La rueda gira despacio (más ligero con la intensidad) y las ampolletas del borde siguen
//! un juego de luces que cambia en cada sección: una persecución que avanza con el pulso,
//! luces que se alternan en cada golpe, un arcoíris que da vueltas o destellos al azar. En
//! el clímax se encienden todas y llueve challa. A la derecha un carrusel con caballitos
//! que suben y bajan; arriba, guirnaldas de luces; abajo, la gente que se mueve al ritmo.

use crate::analysis::Bands;
use crate::canvas::Canvas;
use crate::color::Rgb;
use crate::palette::Palette;
use crate::plant::{Rng, smoothstep};
use crate::scene::{Frame, Scene};
use crate::scenery::Scenery;

const GROUND: f32 = 0.86;
const BULBS: usize = 32;
const CARS: usize = 12;
const PATTERNS: u32 = 4;
const MAX_CONFETTI: usize = 220;

fn hash(a: u32, b: u32) -> f32 {
    let mut h = a.wrapping_mul(0x9E37_79B1).wrapping_add(b.wrapping_mul(0x85EB_CA77)).wrapping_add(0x68E3_1DA4);
    h ^= h >> 16;
    h = h.wrapping_mul(0x85EB_CA6B);
    h ^= h >> 13;
    h = h.wrapping_mul(0xC2B2_AE35);
    h ^= h >> 16;
    h as f32 / u32::MAX as f32
}

struct Bit {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    age: f32,
    color: Rgb,
}

pub struct Fair {
    pub scenery: Scenery,
    rng: Rng,
    time: f32,
    bands: Bands,
    /// Ángulo de la rueda y su velocidad suavizada.
    angle: f32,
    spin: f32,
    /// Juego de luces: cambia en cada sección.
    pattern: u32,
    beats: u32,
    flash: f32,
    confetti: Vec<Bit>,
    seed: u32,
}

const CAR_COLORS: [Rgb; 6] = [
    Rgb(0.90, 0.25, 0.30),
    Rgb(0.20, 0.60, 0.90),
    Rgb(0.95, 0.75, 0.20),
    Rgb(0.30, 0.75, 0.45),
    Rgb(0.80, 0.40, 0.85),
    Rgb(0.95, 0.55, 0.25),
];

impl Fair {
    pub fn new(seed: u64) -> Self {
        let mut scenery = Scenery::new(seed ^ 0xFA12_0001);
        scenery.bare = true;
        let mut rng = Rng::new(seed ^ 0xFA12_C0DE);
        let seed = (rng.next() * 1e6) as u32;
        Fair { scenery, rng, time: 0.0, bands: Bands::default(), angle: 0.0, spin: 0.15, pattern: 0, beats: 0, flash: 0.0, confetti: Vec::new(), seed }
    }

    fn burst(&mut self, x: f32, y: f32, count: usize, pal: &[Rgb]) {
        for _ in 0..count {
            if self.confetti.len() >= MAX_CONFETTI {
                break;
            }
            let a = self.rng.range(0.0, std::f32::consts::TAU);
            let s = self.rng.range(0.05, 0.3);
            let color = pal[(self.rng.next() * pal.len() as f32) as usize % pal.len()];
            self.confetti.push(Bit { x, y, vx: a.cos() * s * 0.6, vy: a.sin() * s - 0.15, age: 0.0, color });
        }
    }

    fn advance(&mut self, f: &Frame) {
        let (dt, b) = (f.dt, f.bands);
        self.time += dt;
        self.bands = *b;
        let tempo = if b.song.bpm > 0.0 { (b.song.bpm / 120.0).clamp(0.6, 1.5) } else { 1.0 };
        let target = if f.playing { (0.10 + 0.25 * b.intensity.min(1.0)) * tempo } else { 0.03 };
        self.spin += (target - self.spin) * (1.0 - (-dt / 2.0).exp());
        self.angle = (self.angle + self.spin * dt) % std::f32::consts::TAU;
        self.flash *= (-dt / 0.8).exp();
        if f.playing {
            if b.beat {
                self.beats = self.beats.wrapping_add(1);
            }
            if b.section {
                self.pattern = (self.pattern + 1) % PATTERNS;
            }
            if b.climax {
                self.flash = 1.0;
                let colors = CAR_COLORS;
                for i in 0..5 {
                    self.burst(0.15 + 0.17 * i as f32, 0.02, 30, &colors);
                }
            }
        }
        for c in &mut self.confetti {
            c.age += dt;
            c.vy += dt * 0.12;
            c.vx *= (-dt * 0.8).exp();
            c.x += (c.vx + (self.time * 3.0 + c.age * 7.0).sin() * 0.01) * dt;
            c.y += c.vy * dt;
        }
        self.confetti.retain(|c| c.age < 6.0 && c.y < GROUND + 0.05);
        self.scenery.update(dt, b, f.progress, f.playing, 1.0, &[]);
    }

    /// ¿Está prendida la ampolleta `i` del borde? Y de qué color.
    fn bulb(&self, i: usize, pal: &Palette) -> (bool, Rgb) {
        let warm = [Rgb(1.0, 0.85, 0.40), Rgb(1.0, 0.95, 0.85), pal.petal.mix(Rgb::WHITE, 0.3), Rgb(0.45, 0.90, 1.0)];
        let base = warm[i % warm.len()];
        if self.flash > 0.3 {
            return (true, Rgb(1.0, 0.95, 0.75));
        }
        let phase = self.bands.beat_phase.clamp(0.0, 1.0);
        let b = self.beats as usize;
        match self.pattern {
            // Persecución: grupos que avanzan con el pulso.
            0 => {
                let k = ((b as f32 + phase) * 4.0) as usize;
                ((i + k).is_multiple_of(4), base)
            }
            // Alternadas: pares e impares se turnan en cada golpe.
            1 => ((i + b).is_multiple_of(2), base),
            // Arcoíris que da vueltas: todas prendidas.
            2 => {
                let h = (i as f32 / BULBS as f32 + self.time * 0.15).fract();
                (true, rainbow(h))
            }
            // Destellos al azar, nuevos en cada golpe.
            _ => (hash(i as u32 ^ self.seed, b as u32) < 0.45, base),
        }
    }
}

/// Un color del arcoíris, de 0 a 1.
fn rainbow(h: f32) -> Rgb {
    let stops = [Rgb(1.0, 0.3, 0.3), Rgb(1.0, 0.8, 0.2), Rgb(0.3, 1.0, 0.4), Rgb(0.3, 0.7, 1.0), Rgb(0.8, 0.4, 1.0)];
    let x = h * stops.len() as f32;
    let (i, k) = (x as usize % stops.len(), x.fract());
    stops[i].mix(stops[(i + 1) % stops.len()], k)
}

/// Línea gruesa de (x0, y0) a (x1, y1).
fn bar(canvas: &mut Canvas, x0: f32, y0: f32, x1: f32, y1: f32, width: f32, c: Rgb) {
    let steps = ((x1 - x0).abs().max((y1 - y0).abs()) * 1.5).max(1.0) as i32;
    let half = (width / 2.0).max(0.5);
    for s in 0..=steps {
        let t = s as f32 / steps as f32;
        let (x, y) = (x0 + (x1 - x0) * t, y0 + (y1 - y0) * t);
        for dx in -(half as i32)..=(half as i32).max(0) {
            canvas.solid(x as i32 + dx, y as i32, c);
        }
    }
}

impl Scene for Fair {
    fn update(&mut self, frame: &Frame, _w: usize, _h: usize) {
        self.advance(frame);
    }

    fn draw(&self, canvas: &mut Canvas, pal: &Palette) {
        let (w, h) = (canvas.w as f32, canvas.px_h() as f32);
        if w < 2.0 || h < 2.0 {
            return;
        }
        let ground = (h * GROUND).floor();
        let t = self.time;
        let slow = (t * 0.4) as u32;
        // Cielo de noche, más tibio abajo por las luces de la feria.
        canvas.clear(|x, y| {
            let v = y as f32 / ground;
            if v >= 1.0 {
                return Rgb(0.09, 0.06, 0.09);
            }
            let mut c = Rgb(0.03, 0.03, 0.10).mix(Rgb(0.13, 0.07, 0.20), smoothstep(0.1, 1.0, v)).add(Rgb(0.35, 0.18, 0.10), 0.25 * smoothstep(0.6, 1.0, v));
            if v < 0.6 && hash(x as u32 ^ self.seed, y as u32) < 0.008 {
                c = c.add(Rgb::WHITE, 0.2 + 0.4 * hash(x as u32, slow + y as u32));
            }
            c.mix(pal.bg_bottom, 0.04).add(Rgb(1.0, 0.95, 0.8), 0.12 * self.flash * (1.0 - v))
        });
        let scale = h / 60.0;
        // La rueda.
        let r = (h * 0.36).min(w * 0.27);
        let (cx, cy) = (w * 0.36, ground - r - h * 0.05);
        let metal = Rgb(0.30, 0.30, 0.38);
        bar(canvas, cx, cy, cx - r * 0.55, ground, (1.5 * scale).max(1.0), metal.scale(0.8));
        bar(canvas, cx, cy, cx + r * 0.55, ground, (1.5 * scale).max(1.0), metal.scale(0.8));
        let spokes = 16;
        for i in 0..spokes {
            let a = self.angle + i as f32 / spokes as f32 * std::f32::consts::TAU;
            bar(canvas, cx, cy, cx + a.cos() * r, cy + a.sin() * r, 1.0, metal.scale(0.7));
        }
        // El borde con sus ampolletas.
        let steps = (r * 7.0) as i32;
        for s in 0..steps {
            let a = s as f32 / steps as f32 * std::f32::consts::TAU;
            canvas.solid((cx + a.cos() * r) as i32, (cy + a.sin() * r) as i32, metal);
        }
        for i in 0..BULBS {
            let a = self.angle + i as f32 / BULBS as f32 * std::f32::consts::TAU;
            let (bx, by) = (cx + a.cos() * r, cy + a.sin() * r);
            let (on, color) = self.bulb(i, pal);
            if on {
                canvas.solid(bx as i32, by as i32, color);
                canvas.glow(bx as i32, by as i32, color, 0.3);
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    canvas.paint(bx as i32 + dx, by as i32 + dy, color, 0.3);
                }
            } else {
                canvas.solid(bx as i32, by as i32, color.scale(0.18));
            }
        }
        // Eje al centro, que brilla con el volumen.
        let hub = (2.0 * scale).max(1.0) as i32;
        for dy in -hub..=hub {
            for dx in -hub..=hub {
                if dx * dx + dy * dy <= hub * hub {
                    canvas.solid(cx as i32 + dx, cy as i32 + dy, Rgb(1.0, 0.85, 0.5).scale(0.6 + 0.4 * self.bands.level.min(1.0)));
                }
            }
        }
        // Las cabinas: cuelgan del borde y siempre quedan derechas.
        let (car_w, car_h) = ((4.0 * scale).max(3.0), (3.0 * scale).max(2.0));
        for i in 0..CARS {
            let a = self.angle + (i as f32 + 0.5) / CARS as f32 * std::f32::consts::TAU;
            let (px, py) = (cx + a.cos() * r, cy + a.sin() * r);
            let hang = car_h * 0.6;
            bar(canvas, px, py, px, py + hang, 1.0, metal);
            let color = CAR_COLORS[i % CAR_COLORS.len()];
            let (x0, y0) = (px - car_w / 2.0, py + hang);
            for y in y0 as i32..(y0 + car_h) as i32 {
                for x in x0 as i32..(x0 + car_w) as i32 {
                    let roof = y == y0 as i32;
                    canvas.solid(x, y, if roof { color.add(Rgb::WHITE, 0.25) } else { color.scale(0.85) });
                }
            }
            // Ventanita encendida.
            canvas.solid(px as i32, (y0 + car_h * 0.45) as i32, Rgb(1.0, 0.9, 0.6));
        }
        // Carrusel a la derecha: techo a rayas, ampolletas en el alero y caballitos.
        let (kx, kw) = (w * 0.78, (w * 0.17).max(8.0));
        let roof_y = ground - h * 0.30;
        let roof_h = h * 0.09;
        for y in roof_y as i32..(roof_y + roof_h) as i32 {
            let k = (y as f32 - roof_y) / roof_h;
            let half = kw * 0.5 * k.max(0.05);
            for x in (kx - half) as i32..(kx + half) as i32 {
                let stripe = (((x as f32 - kx) / half.max(1.0) * 4.0 / k.max(0.2)).floor() as i32).rem_euclid(2) == 0;
                canvas.solid(x, y, if stripe { Rgb(0.85, 0.20, 0.25) } else { Rgb(0.95, 0.92, 0.85) });
            }
        }
        let eave = roof_y + roof_h;
        for i in 0..12 {
            let x = kx - kw / 2.0 + kw * (i as f32 + 0.5) / 12.0;
            let on = hash(i ^ self.seed, self.beats / 2) < 0.6 || self.flash > 0.3;
            let c = if i % 2 == 0 { Rgb(1.0, 0.85, 0.4) } else { Rgb(1.0, 0.5, 0.6) };
            canvas.solid(x as i32, eave as i32, if on { c } else { c.scale(0.2) });
        }
        let base_y = ground - 1.0;
        for x in (kx - kw / 2.0) as i32..(kx + kw / 2.0) as i32 {
            canvas.solid(x, base_y as i32, Rgb(0.35, 0.25, 0.20));
        }
        let horses = 4;
        for i in 0..horses {
            let x = kx - kw * 0.38 + kw * 0.76 * i as f32 / (horses - 1) as f32;
            bar(canvas, x, eave + 1.0, x, base_y, 1.0, Rgb(0.8, 0.7, 0.35));
            // Suben y bajan al compás, unos al revés de otros.
            let phase = self.bands.beat_phase * std::f32::consts::TAU + i as f32 * std::f32::consts::PI;
            let hy = (eave + base_y) / 2.0 + phase.sin() * h * 0.025;
            let body = Rgb(0.95, 0.92, 0.88);
            for dy in 0..(2.0 * scale).max(2.0) as i32 {
                for dx in -(2.0 * scale).max(2.0) as i32..=(2.0 * scale).max(2.0) as i32 {
                    canvas.solid(x as i32 + dx, hy as i32 + dy, body);
                }
            }
            canvas.solid(x as i32 + (2.5 * scale).max(2.0) as i32, hy as i32 - 1, body);
        }
        // Guirnaldas de luces que cuelgan entre la rueda y el carrusel, y hacia el borde.
        for (x0, x1, top) in [(cx + r * 0.2, kx - kw * 0.4, h * 0.12), (kx + kw * 0.4, w + 2.0, h * 0.18)] {
            let n = ((x1 - x0) / (3.0 * scale).max(3.0)) as i32;
            for i in 0..=n.max(1) {
                let k = i as f32 / n.max(1) as f32;
                let x = x0 + (x1 - x0) * k;
                let sag = 4.0 * k * (1.0 - k) * h * 0.08;
                let y = top + sag;
                canvas.solid(x as i32, y as i32, Rgb(0.25, 0.22, 0.25));
                let twinkle = hash(i as u32 ^ self.seed, self.beats) < 0.7;
                let c = [Rgb(1.0, 0.8, 0.3), Rgb(1.0, 0.4, 0.5), Rgb(0.4, 0.9, 1.0), Rgb(0.6, 1.0, 0.5)][i as usize % 4];
                canvas.solid(x as i32, y as i32 + 1, if twinkle || self.flash > 0.3 { c } else { c.scale(0.25) });
            }
        }
        // La gente: siluetas que se mueven al ritmo; algunos con globos.
        let dark = Rgb(0.01, 0.01, 0.02);
        let disc = |canvas: &mut Canvas, x: f32, y: f32, r: f32, c: Rgb| {
            let n = r.ceil() as i32;
            for dy in -n..=n {
                for dx in -n..=n {
                    if (dx * dx + dy * dy) as f32 <= r * r + 0.3 {
                        canvas.solid((x + dx as f32) as i32, (y + dy as f32) as i32, c);
                    }
                }
            }
        };
        let head = (1.3 * scale).max(1.5);
        let people = (w / (head * 4.2)) as i32;
        for i in 0..people {
            let x = (i as f32 + 0.5) * w / people as f32 + (hash(i as u32 ^ self.seed, 1) - 0.5) * head;
            // Más altos que el suelo: las cabezas se recortan contra el resplandor de la feria.
            let tall = h * (0.15 + 0.04 * hash(i as u32 ^ self.seed, 2));
            let bob = if (i as u32 + self.beats).is_multiple_of(2) && self.bands.beat_phase < 0.3 { 1.0 } else { 0.0 };
            let top = h - tall - bob;
            disc(canvas, x, top + head, head, dark);
            // Cuello corto y hombros redondos que se abren hacia abajo.
            let body_top = top + head * 2.0;
            for y in body_top as i32..h as i32 {
                let k = smoothstep(0.0, head * 1.6, y as f32 - body_top);
                let half = head * (0.6 + 1.3 * k);
                for dx in -(half as i32)..=half as i32 {
                    canvas.solid(x as i32 + dx, y, dark);
                }
            }
            if hash(i as u32 ^ self.seed, 3) < 0.15 {
                let (gx, gy) = (x + head * 1.5, top - h * 0.08 + (t * 1.3 + i as f32).sin());
                bar(canvas, x + head * 1.2, body_top + head, gx, gy, 1.0, Rgb(0.45, 0.45, 0.45));
                let gc = CAR_COLORS[(i as usize) % CAR_COLORS.len()].add(Rgb::WHITE, 0.15);
                let gr = (1.6 * scale).max(1.6);
                disc(canvas, gx, gy - gr, gr, gc);
                canvas.solid((gx - gr * 0.4) as i32, (gy - gr * 1.4) as i32, gc.add(Rgb::WHITE, 0.4));
            }
        }
        // Challa.
        for c in &self.confetti {
            let a = (1.0 - c.age / 6.0).min(1.0);
            canvas.paint((c.x * w) as i32, (c.y * h) as i32, c.color.add(Rgb::WHITE, 0.15), a);
        }
    }

    fn new_track(&mut self) {
        self.pattern = (self.rng.next() * PATTERNS as f32) as u32 % PATTERNS;
        self.scenery.fade();
    }

    /// Un click lanza challa desde ahí y cambia el juego de luces.
    fn poke(&mut self, x: f32, y: f32) {
        self.pattern = (self.pattern + 1) % PATTERNS;
        self.burst(x, y, 40, &CAR_COLORS);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(s: &mut Fair, bands: &Bands, seconds: f32) {
        for _ in 0..(seconds * 60.0) as usize {
            s.update(&Frame { dt: 1.0 / 60.0, bands, progress: Some(0.5), song_len: 180.0, playing: true }, 120, 34);
        }
    }

    #[test]
    fn the_wheel_turns_faster_when_intense() {
        let mut calm = Fair::new(1);
        let mut wild = Fair::new(1);
        run(&mut calm, &Bands::default(), 8.0);
        run(&mut wild, &Bands { intensity: 1.0, ..Bands::default() }, 8.0);
        assert!(wild.spin > calm.spin * 2.0);
    }

    #[test]
    fn sections_change_the_lights_and_the_climax_lights_everything() {
        let mut s = Fair::new(2);
        let pal = Palette::default();
        run(&mut s, &Bands { section: true, ..Bands::default() }, 1.0 / 60.0);
        assert_eq!(s.pattern, 1);
        // Alternadas: con cada golpe se dan vuelta.
        let before: Vec<bool> = (0..BULBS).map(|i| s.bulb(i, &pal).0).collect();
        run(&mut s, &Bands { beat: true, ..Bands::default() }, 1.0 / 60.0);
        let after: Vec<bool> = (0..BULBS).map(|i| s.bulb(i, &pal).0).collect();
        assert!(before.iter().zip(&after).all(|(a, b)| a != b));
        run(&mut s, &Bands { climax: true, ..Bands::default() }, 1.0 / 60.0);
        assert!((0..BULBS).all(|i| s.bulb(i, &pal).0));
        assert!(!s.confetti.is_empty());
        run(&mut s, &Bands::default(), 7.0);
        assert!(s.confetti.is_empty());
    }

    #[test]
    fn a_click_throws_confetti_and_changes_the_pattern() {
        let mut s = Fair::new(3);
        let p = s.pattern;
        s.poke(0.5, 0.4);
        assert_ne!(s.pattern, p);
        assert_eq!(s.confetti.len(), 40);
    }

    #[test]
    fn draws_at_any_size() {
        let mut s = Fair::new(4);
        let bands = Bands { level: 1.0, intensity: 1.0, beat: true, climax: true, section: true, ..Bands::default() };
        run(&mut s, &bands, 1.0);
        for (w, h) in [(1, 1), (3, 2), (20, 5), (80, 24), (220, 60)] {
            let mut canvas = Canvas::new(w, h);
            s.draw(&mut canvas, &Palette::default());
        }
    }
}

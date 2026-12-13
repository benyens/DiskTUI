//! Escena "synthwave": un atardecer retro de los ochenta.
//!
//! Un sol enorme con franjas que bajan, cerros de neón a los lados, palmeras en silueta y
//! una cuadrícula que corre hacia nosotros al ritmo de la canción: más rápido mientras más
//! intensa. Las líneas de la cuadrícula se encienden en cada pulso, y cambian de cian a
//! magenta en cada cambio de sección. En el clímax el cielo destella y cruzan estrellas
//! fugaces.
//!
//! La cuadrícula es una perspectiva sencilla: para cada fila del piso, la distancia al
//! suelo es `alto de la cámara × foco / filas bajo el horizonte`. Con esa distancia se ve
//! si el píxel cae sobre una línea del suelo, sin dibujar líneas una por una.
//!
//! Con el pase de pixel art (método pixelcore): todo el cuadro a escalones fijos de color.

use crate::analysis::Bands;
use crate::canvas::Canvas;
use crate::color::Rgb;
use crate::palette::Palette;
use crate::plant::{Rng, smoothstep};
use crate::scene::{Frame, Scene};
use crate::scenery::Scenery;

/// Dónde está el horizonte, como fracción del alto.
const HORIZON: f32 = 0.56;
/// Tamaño de cada casilla del suelo, en unidades del mundo (la cámara está a 1 de altura).
const CELL: f32 = 0.25;
const MAX_COMETS: usize = 8;

const CYAN: Rgb = Rgb(0.20, 0.90, 1.00);
const MAGENTA: Rgb = Rgb(1.00, 0.25, 0.85);

fn hash(a: u32, b: u32) -> f32 {
    let mut h = a.wrapping_mul(0x9E37_79B1).wrapping_add(b.wrapping_mul(0x85EB_CA77)).wrapping_add(0x68E3_1DA4);
    h ^= h >> 16;
    h = h.wrapping_mul(0x85EB_CA6B);
    h ^= h >> 13;
    h = h.wrapping_mul(0xC2B2_AE35);
    h ^= h >> 16;
    h as f32 / u32::MAX as f32
}

/// Qué tanto cae un píxel sobre una línea de una cuadrícula: `t` es la posición en
/// casillas, `step` cuánto avanza `t` de un píxel al siguiente. 1 justo en la línea.
fn on_line(t: f32, step: f32, width: f32) -> f32 {
    let d = (t - t.round()).abs();
    let crisp = (1.0 - d / (step * width).max(1e-4)).clamp(0.0, 1.0);
    // Cuando las líneas quedan a pocos píxeles entre sí, dibujarlas una por una hace
    // patrones raros (moiré). A esa distancia se reemplazan por su brillo promedio: el
    // suelo lejano se ve como un resplandor parejo del color de la cuadrícula.
    let far = smoothstep(0.22, 0.55, step);
    let average = (step * width * 0.5).min(0.5);
    crisp * (1.0 - far) + average * far
}

struct Comet {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    age: f32,
}

pub struct Synth {
    pub scenery: Scenery,
    rng: Rng,
    time: f32,
    bands: Bands,
    /// Cuánto ha avanzado la cuadrícula, en casillas.
    travel: f32,
    /// Velocidad suavizada, en casillas por segundo.
    speed: f32,
    /// Destello de cada pulso: 1 en el golpe, baja solo.
    pulse: f32,
    /// Destello del clímax.
    flash: f32,
    /// Color de la cuadrícula: 0 cian, 1 magenta. Cambia en cada sección.
    hue: f32,
    hue_target: f32,
    comets: Vec<Comet>,
    seed: u32,
}

impl Synth {
    pub fn new(seed: u64) -> Self {
        let mut scenery = Scenery::new(seed ^ 0x5717_0001);
        scenery.bare = true;
        let mut rng = Rng::new(seed ^ 0x5717_4E0E);
        let seed = (rng.next() * 1e6) as u32;
        Synth {
            scenery,
            rng,
            time: 0.0,
            bands: Bands::default(),
            travel: 0.0,
            speed: 1.0,
            pulse: 0.0,
            flash: 0.0,
            hue: 0.0,
            hue_target: 0.0,
            comets: Vec::new(),
            seed,
        }
    }

    fn launch(&mut self, x: f32, y: f32) {
        if self.comets.len() < MAX_COMETS {
            let speed = self.rng.range(0.35, 0.6);
            // Hacia el centro: así se ve el recorrido entero.
            let dir = if x > 0.5 { -1.0 } else { 1.0 };
            self.comets.push(Comet { x, y, vx: dir * speed, vy: speed * 0.35, age: 0.0 });
        }
    }

    fn advance(&mut self, f: &Frame) {
        let (dt, b) = (f.dt, f.bands);
        self.time += dt;
        self.bands = *b;
        let tempo = if b.song.bpm > 0.0 { (b.song.bpm / 120.0).clamp(0.6, 1.6) } else { 1.0 };
        let target = if f.playing { tempo * (1.0 + 2.5 * b.intensity.min(1.0)) } else { 0.15 };
        self.speed += (target - self.speed) * (1.0 - (-dt / 1.5).exp());
        self.travel = (self.travel + self.speed * dt) % 1000.0;
        self.pulse *= (-dt / 0.25).exp();
        self.flash *= (-dt / 0.6).exp();
        if f.playing {
            if b.beat || b.kick {
                self.pulse = 1.0;
            }
            if b.section {
                self.hue_target = 1.0 - self.hue_target;
            }
            if b.climax {
                self.flash = 1.0;
                self.hue_target = 1.0 - self.hue_target;
                for _ in 0..3 {
                    let (x, y) = (self.rng.range(0.1, 0.9), self.rng.range(0.03, 0.3));
                    self.launch(x, y);
                }
            }
        }
        self.hue += (self.hue_target - self.hue) * (1.0 - (-dt / 1.2).exp());
        for c in &mut self.comets {
            c.age += dt;
            c.x += c.vx * dt;
            c.y += c.vy * dt;
        }
        self.comets.retain(|c| c.age < 1.6 && c.y < HORIZON);
        self.scenery.update(dt, b, f.progress, f.playing, 1.0, &[]);
    }

    /// El destello del pulso en tres escalones: cada cambio de brillo obliga a la terminal
    /// a redibujar toda la cuadrícula, así que mejor pocos cambios y marcados.
    fn beat_glow(&self) -> f32 {
        (self.pulse * 3.0).round() / 3.0
    }

    fn grid_color(&self) -> Rgb {
        CYAN.mix(MAGENTA, self.hue)
    }

    fn sky(&self, v: f32, pal: &Palette) -> Rgb {
        let top = Rgb(0.04, 0.02, 0.11);
        let mid = Rgb(0.22, 0.05, 0.30);
        let low = Rgb(0.90, 0.32, 0.48);
        top.mix(mid, smoothstep(0.0, 0.65, v)).mix(low, smoothstep(0.55, 1.0, v)).mix(pal.accent, 0.06)
    }

    /// El sol: degradé de amarillo a rosado, con franjas recortadas en la mitad de abajo
    /// que van bajando despacio. Devuelve `None` en las franjas (ahí se ve el cielo).
    fn sun(&self, x: f32, y: f32, cx: f32, cy: f32, r: f32) -> Option<Rgb> {
        let (dx, dy) = (x - cx, y - cy);
        if dx * dx + dy * dy > r * r {
            return None;
        }
        let t = (dy / r + 1.0) / 2.0;
        if t > 0.45 {
            let k = ((t - 0.45) / 0.55).min(1.0);
            let stripes = (t * 9.0 - self.time * 0.25).rem_euclid(1.0);
            if stripes < 0.10 + 0.5 * k {
                return None;
            }
        }
        let c = Rgb(1.0, 0.92, 0.35).mix(Rgb(1.0, 0.52, 0.22), smoothstep(0.1, 0.55, t)).mix(Rgb(0.95, 0.22, 0.58), smoothstep(0.5, 1.0, t));
        Some(c.add(Rgb::WHITE, 0.25 * self.flash))
    }

    /// Altura de los cerros (en píxeles sobre el horizonte) en la columna `x`. Al centro son
    /// bajos para que se vea el sol.
    fn ridge(&self, x: f32, w: f32, h: f32, layer: u32) -> f32 {
        let u = x / h;
        let s = self.seed as f32 * 0.001 + layer as f32 * 2.3;
        let n = (u * 3.1 + s).sin() * 0.5 + (u * 7.3 - s).sin() * 0.3 + (1.0 - (u * 13.0 + s).sin().abs()) * 0.2;
        let side = ((x - w / 2.0).abs() / (w / 2.0)).clamp(0.0, 1.0);
        let tall = if layer == 0 { 0.16 } else { 0.10 };
        h * tall * (0.25 + 0.75 * side) * (0.55 + 0.45 * n)
    }

    /// Una palmera en silueta: tronco curvo y una copa de hojas largas que caen, con
    /// hojuelas a lo largo, meciéndose.
    fn draw_palm(&self, canvas: &mut Canvas, base_x: f32, lean: f32, tall: f32, sway: f32) {
        let h = canvas.px_h() as f32;
        let dark = Rgb(0.03, 0.0, 0.06);
        let base_y = h + 1.0;
        let steps = tall as i32;
        let (mut tx, mut ty) = (base_x, base_y);
        for s in 0..steps {
            let k = s as f32 / steps as f32;
            tx = base_x + lean * tall * k * k + sway * k * k * 2.0;
            ty = base_y - tall * k;
            let thick = (3.0 - 1.8 * k).max(1.0) as i32;
            for d in 0..thick {
                canvas.solid(tx as i32 + d, ty as i32, dark);
            }
        }
        let len = tall * 0.5;
        for leaf in 0..9 {
            // Hojas repartidas en abanico; las de los lados caen más.
            let spread = leaf as f32 / 8.0;
            let a = std::f32::consts::PI * (1.05 + 0.9 * spread);
            let (dx, dy) = (a.cos(), a.sin());
            let side = (spread - 0.5).abs() * 2.0;
            let segments = (len * 1.4) as i32;
            for s in 0..segments {
                let k = s as f32 / segments as f32;
                let droop = k * k * len * (0.35 + 0.55 * side);
                let x = tx + dx * len * k * (0.8 + 0.2 * side) + sway * k;
                let y = ty + dy * len * k * 0.5 + droop;
                let thick = if k < 0.6 { 2 } else { 1 };
                for t in 0..thick {
                    canvas.solid(x as i32, y as i32 + t, dark);
                }
                // Hojuelas: rayitas que cuelgan a lo largo de la hoja.
                if s % 2 == 0 && k > 0.15 && k < 0.95 {
                    let hang = (1.0 - k) * len * 0.12 + 1.0;
                    for t in 1..=hang as i32 {
                        canvas.solid(x as i32 + (t as f32 * dx * 0.3) as i32, y as i32 + 1 + t, dark);
                    }
                }
            }
        }
    }
}

impl Scene for Synth {
    fn update(&mut self, frame: &Frame, _w: usize, _h: usize) {
        self.advance(frame);
    }

    fn draw(&self, canvas: &mut Canvas, pal: &Palette) {
        let (w, h) = (canvas.w as f32, canvas.px_h() as f32);
        if w < 2.0 || h < 2.0 {
            return;
        }
        let horizon = (h * HORIZON).floor();
        let r = (h * 0.30).min(w * 0.22).max(2.0);
        let (cx, cy) = (w / 2.0, horizon - r * 0.6);
        let slow = (self.time * 0.5) as u32;
        let flash = self.flash;
        // Cielo, estrellas y sol.
        canvas.clear(|x, y| {
            let (fx, fy) = (x as f32, y as f32);
            if fy >= horizon {
                return Rgb(0.0, 0.0, 0.0);
            }
            let v = fy / horizon;
            let mut c = self.sky(v, pal).add(Rgb(1.0, 0.6, 0.9), 0.25 * flash * v);
            if let Some(sun) = self.sun(fx + 0.5, fy + 0.5, cx, cy, r) {
                return sun;
            }
            // Halo del sol, que late con el pulso.
            let d = ((fx - cx).powi(2) + (fy - cy).powi(2)).sqrt() - r;
            if d > 0.0 && d < r * 0.5 {
                c = c.add(Rgb(1.0, 0.45, 0.55), (0.26 + 0.2 * flash) * (1.0 - d / (r * 0.5)).powi(2));
            }
            if v < 0.7 && hash(x as u32 ^ self.seed, y as u32) < 0.010 {
                let twinkle = hash(x as u32, slow.wrapping_add(y as u32 * 7));
                c = c.add(Rgb::WHITE, 0.25 + 0.5 * twinkle * (1.0 - v));
            }
            c
        });
        // Cerros de neón: dos capas, con el borde encendido.
        let edge = self.grid_color().mix(MAGENTA, 0.5);
        for layer in 0..2u32 {
            let body = if layer == 0 { Rgb(0.10, 0.03, 0.18) } else { Rgb(0.06, 0.01, 0.11) };
            for x in 0..canvas.w as i32 {
                let top = horizon - self.ridge(x as f32, w, h, layer);
                for y in top.ceil() as i32..horizon as i32 {
                    // Líneas de alambre bajando por las laderas.
                    let wire = (x + (y - top as i32) / 2).rem_euclid(7) == 0;
                    let c = if wire { body.add(edge, 0.12) } else { body };
                    canvas.solid(x, y, c);
                }
                canvas.solid(x, top.ceil() as i32 - 1, body.mix(edge, 0.7 - 0.25 * layer as f32 + 0.3 * self.beat_glow()));
            }
        }
        // El piso: cuadrícula en perspectiva.
        let focus = h * 0.9;
        let color = self.grid_color();
        let glow = 0.55 + 0.45 * self.beat_glow() + 0.4 * (flash * 3.0).round() / 3.0;
        let floor = (h - horizon).max(1.0);
        for y in horizon as i32..h as i32 {
            let dy = y as f32 - horizon + 0.5;
            // Distancia al trozo de suelo que se ve en esta fila, y cuánto cambia por fila.
            let z = focus / dy;
            let dz = focus / (dy * dy);
            // Las líneas de lado a lado van más separadas que las de fondo: se leen mejor.
            let along = z / (CELL * 2.0) + self.travel;
            let row_line = on_line(along, dz / (CELL * 2.0), 0.9);
            // Niebla: cerca del horizonte las líneas se pierden.
            let fog = smoothstep(0.0, floor * 0.35, dy);
            let haze = Rgb(0.85, 0.30, 0.50).scale(0.22 * (1.0 - smoothstep(0.0, floor * 0.5, dy)));
            for x in 0..canvas.w as i32 {
                let across = (x as f32 + 0.5 - w / 2.0) / dy / CELL;
                let step = 1.0 / dy / CELL;
                let col_line = on_line(across, step, 0.9);
                let col_glow = on_line(across, step, 2.6) * 0.35;
                // En pocos escalones: así una línea que avanza medio píxel no obliga a
                // redibujar todas las filas de alrededor en cada cuadro.
                let line = (row_line.max(col_line).max(col_glow) * 4.0).round() / 4.0;
                // Reflejo del sol en el piso, justo debajo de él.
                let streak = (-(x as f32 - cx).abs() / (r * 0.5)).exp() * (1.0 - dy / floor) * 0.25;
                let mut c = Rgb(0.04, 0.01, 0.08).add(haze, 1.0).add(Rgb(1.0, 0.4, 0.6), streak);
                c = c.add(color, line * glow * fog);
                canvas.solid(x, y, c);
            }
        }
        // Palmeras a los lados, meciéndose con los graves.
        let sway = (self.time * 0.7).sin() * 1.5 + self.bands.bass.min(1.0) * 1.2;
        self.draw_palm(canvas, w * 0.07, -0.18, h * 0.78, sway);
        self.draw_palm(canvas, w * 0.92, 0.16, h * 0.66, sway * 0.8);
        // Estrellas fugaces.
        for c in &self.comets {
            let fade = (1.0 - c.age / 1.6).max(0.0);
            for k in 0..10 {
                let back = k as f32 * 0.012;
                let (x, y) = ((c.x - c.vx * back) * w, (c.y - c.vy * back) * h);
                if y < horizon {
                    canvas.paint(x as i32, y as i32, Rgb(1.0, 0.95, 1.0), fade * (1.0 - k as f32 / 10.0));
                }
            }
        }
        // Todo a escalones fijos de color (los glifos y el Braille quedan aparte).
        for c in canvas.pixels_mut() {
            *c = c.posterize();
        }
    }

    fn new_track(&mut self) {
        self.comets.clear();
        self.hue_target = if self.rng.next() < 0.5 { 0.0 } else { 1.0 };
        self.scenery.fade();
    }

    /// Un click lanza una estrella fugaz desde ahí (si es en el cielo) o enciende la
    /// cuadrícula (si es en el piso).
    fn poke(&mut self, x: f32, y: f32) {
        if y < HORIZON {
            self.launch(x, y);
        } else {
            self.pulse = 1.0;
            self.hue_target = 1.0 - self.hue_target;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(s: &mut Synth, bands: &Bands, seconds: f32) {
        for _ in 0..(seconds * 60.0) as usize {
            s.update(&Frame { dt: 1.0 / 60.0, bands, progress: Some(0.5), song_len: 180.0, playing: true }, 120, 34);
        }
    }

    #[test]
    fn the_grid_runs_faster_when_the_song_is_intense() {
        let mut calm = Synth::new(1);
        let mut loud = Synth::new(1);
        run(&mut calm, &Bands::default(), 8.0);
        run(&mut loud, &Bands { intensity: 1.0, ..Bands::default() }, 8.0);
        assert!(loud.speed > calm.speed * 2.5, "{} {}", loud.speed, calm.speed);
        assert!(loud.travel > calm.travel);
    }

    #[test]
    fn sections_swap_the_grid_color_and_climaxes_flash() {
        let mut s = Synth::new(2);
        run(&mut s, &Bands { section: true, ..Bands::default() }, 1.0 / 60.0);
        assert_eq!(s.hue_target, 1.0);
        run(&mut s, &Bands::default(), 6.0);
        assert!(s.hue > 0.95);
        run(&mut s, &Bands { climax: true, ..Bands::default() }, 1.0 / 60.0);
        assert!(s.flash > 0.9 && s.comets.len() == 3);
        run(&mut s, &Bands::default(), 3.0);
        assert!(s.flash < 0.01 && s.comets.is_empty());
    }

    #[test]
    fn lines_are_found_without_drawing_them() {
        assert!((on_line(3.0, 0.1, 1.0) - 1.0).abs() < 1e-5);
        assert_eq!(on_line(3.5, 0.1, 1.0), 0.0);
        // Lejos, con las líneas muy juntas, un brillo parejo en vez de líneas sueltas.
        assert!((on_line(3.5, 0.95, 1.0) - on_line(3.0, 0.95, 1.0)).abs() < 0.05);
        assert!(on_line(3.05, 0.1, 1.0) > 0.4);
    }

    #[test]
    fn the_sun_has_stripes_only_below_its_middle() {
        let s = Synth::new(3);
        let (cx, cy, r) = (50.0, 50.0, 20.0);
        // Arriba del centro, siempre sol.
        for y in 31..50 {
            assert!(s.sun(cx, y as f32, cx, cy, r).is_some(), "fila {y}");
        }
        let cut = (50..70).filter(|&y| s.sun(cx, y as f32, cx, cy, r).is_none()).count();
        assert!(cut > 3, "{cut} filas recortadas");
        assert!(s.sun(cx + 25.0, cy, cx, cy, r).is_none());
    }

    #[test]
    fn draws_at_any_size() {
        let mut s = Synth::new(4);
        let bands = Bands { level: 1.0, bass: 1.0, intensity: 1.0, kick: true, beat: true, climax: true, section: true, ..Bands::default() };
        run(&mut s, &bands, 1.0);
        s.poke(0.3, 0.2);
        s.poke(0.6, 0.8);
        for (w, h) in [(1, 1), (3, 2), (20, 5), (80, 24), (220, 60)] {
            let mut canvas = Canvas::new(w, h);
            s.draw(&mut canvas, &Palette::default());
        }
    }
}

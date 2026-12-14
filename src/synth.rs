//! Escena "synthwave": un atardecer retro de los ochenta.
//!
//! Un sol enorme con franjas que bajan, cerros de neón a los lados, palmeras en silueta y
//! una cuadrícula que corre hacia nosotros al ritmo de la canción: más rápido mientras más
//! intensa. Las líneas de la cuadrícula se encienden en cada pulso, y cambian de cian a
//! magenta en cada cambio de sección. En el clímax el cielo destella y cruzan estrellas
//! fugaces.
//!
//! La cuadrícula es una perspectiva sencilla: para cada fila del piso, la distancia al
//! suelo es `alto de la cámara × foco / filas bajo el horizonte`. Las líneas de lado están
//! donde esa distancia cruza un entero; las que van hacia el fondo se pintan como tramos de
//! px fila por fila (más largos mientras más tendidas), para que queden unidas.
//!
//! Dibujada como pixel art (método pixelcore): cielo en franjas, el sol en ocho tonos con
//! franjas que bajan a saltos y un halo en dos anillos, cerros de polígonos con caras planas
//! y borde de neón, la cuadrícula en líneas de un px (a lo lejos, una de cada dos, que se
//! apagan en una bruma de tres escalones) y palmeras con el tronco a anillos.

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

/// ¿Hay una línea de la cuadrícula (un entero) entre `a` y `b`? Cada fila del piso que cruza
/// una línea la pinta de un px, sin saltarse ninguna ni repetirla.
fn crosses(a: f32, b: f32) -> bool {
    a.floor() != b.floor()
}

/// Los px de una fila que pisa una línea que entra a la fila en `x0` y sale en `x1`: un px si
/// baja casi derecha, un tramo si va tendida. Así las líneas quedan unidas fila con fila, sin
/// huecos ni esquinas dobles.
fn line_run(x0: f32, x1: f32) -> (i32, i32) {
    let (lo, hi) = (x0.min(x1), x0.max(x1));
    if hi - lo <= 1.0 {
        let mid = ((lo + hi) / 2.0).floor() as i32;
        (mid, mid)
    } else {
        ((lo + 0.5).floor() as i32, (hi - 0.5).floor() as i32)
    }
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
    /// Lo que se ve de `travel`: avanza a saltos, 15 veces por segundo.
    shown: f32,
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
            shown: 0.0,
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
        let before = (self.time - dt) * 15.0;
        self.travel = (self.travel + self.speed * dt) % 1000.0;
        if (self.time * 15.0).floor() != before.floor() {
            self.shown = self.travel;
        }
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
            let time = (self.time * 8.0).floor() / 8.0;
            let stripes = (t * 9.0 - time * 0.25).rem_euclid(1.0);
            if stripes < 0.10 + 0.5 * k {
                return None;
            }
        }
        // Ocho tonos de arriba abajo, sin mezclas entre ellos.
        let t = (t * 8.0).floor().min(7.0) / 7.0;
        let c = Rgb(1.0, 0.98, 0.62)
            .mix(Rgb(1.0, 0.90, 0.33), smoothstep(0.0, 0.3, t))
            .mix(Rgb(1.0, 0.52, 0.22), smoothstep(0.25, 0.6, t))
            .mix(Rgb(0.95, 0.22, 0.58), smoothstep(0.55, 1.0, t));
        Some(c.add(Rgb::WHITE, 0.25 * (self.flash * 3.0).round() / 3.0))
    }

    /// Altura de los cerros (en píxeles sobre el horizonte) en la columna `x`. Al centro son
    /// bajos para que se vea el sol.
    fn ridge(&self, x: f32, w: f32, h: f32, layer: u32) -> f32 {
        // Polígonos: rectas entre vértices cada `span` px, cada vértice de su alto.
        let span = (h * 0.14).max(3.0);
        let i = (x / span).floor();
        let k = x / span - i;
        // Cumbres y valles alternados; la capa de adelante, corrida media cumbre.
        let peak = |j: f32| {
            let n = hash(j as i32 as u32 ^ self.seed, layer + 7);
            let side = ((j * span - w / 2.0).abs() / (w / 2.0)).clamp(0.0, 1.0);
            let tall = if layer == 0 { 0.20 } else { 0.11 };
            let high = (j as i32 + layer as i32).rem_euclid(2) == 0;
            h * tall * (0.2 + 0.8 * side) * if high { 0.6 + 0.4 * n } else { 0.1 + 0.3 * n }
        };
        peak(i) + (peak(i + 1.0) - peak(i)) * k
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
            let thick = (3.5 - 1.8 * k).max(2.0) as i32;
            // Anillos del tronco: cada 3 px, una fila un tono más clara; y el borde que mira
            // al sol, con un toque de su luz.
            let ring = if s % 3 == 0 { Rgb(0.10, 0.02, 0.14) } else { dark };
            let facing = if base_x < canvas.w as f32 / 2.0 { thick - 1 } else { 0 };
            for d in 0..thick {
                canvas.solid(tx.round() as i32 + d, ty.round() as i32, if d == facing { Rgb(0.30, 0.06, 0.30) } else { ring });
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
        let r = (h * 0.30).min(w * 0.22).max(2.0).round();
        let (cx, cy) = ((w / 2.0).round(), (horizon - r * 0.6).round());
        let slow = (self.time * 0.5) as u32;
        let flash = (self.flash * 3.0).round() / 3.0;
        let bands = 8.0;
        let star = |x: i32, y: i32| x >= 0 && y >= 0 && hash(x as u32 ^ self.seed.wrapping_mul(3), y as u32 + 911) < 0.0015;
        // Cielo en franjas, estrellas de un px (y unas pocas en cruz), el sol y su halo.
        canvas.clear(|x, y| {
            let (fx, fy) = (x as f32, y as f32);
            if fy >= horizon {
                return Rgb(0.0, 0.0, 0.0);
            }
            let row = (fy / horizon * bands).floor();
            let seam = (1.4 * (fx * 0.08 + row * 2.1).sin()).round();
            let v = (((fy + seam) / horizon * bands).floor().clamp(0.0, bands - 1.0) + 0.5) / bands;
            let mut c = self.sky(v, pal).add(Rgb(1.0, 0.6, 0.9), 0.25 * flash * v);
            let d = ((fx + 0.5 - cx).powi(2) + (fy + 0.5 - cy).powi(2)).sqrt() - r;
            if d < 0.0 {
                // Dentro del disco: el sol, o en sus franjas el cielo un tono más hondo.
                return self.sun(fx + 0.5, fy + 0.5, cx, cy, r).unwrap_or(c.mix(Rgb(0.10, 0.02, 0.18), 0.55));
            }
            if d < r * 0.28 {
                c = c.add(Rgb(1.0, 0.45, 0.55), if d < r * 0.12 { 0.22 } else { 0.10 } + 0.15 * flash);
            }
            if v < 0.7 {
                let (xi, yi) = (x as i32, y as i32);
                if star(xi, yi) {
                    c = c.add(Rgb::WHITE, 0.85 * (1.0 - v));
                } else if star(xi - 1, yi) || star(xi + 1, yi) || star(xi, yi - 1) || star(xi, yi + 1) {
                    c = c.add(Rgb(0.8, 0.7, 1.0), 0.30 * (1.0 - v));
                } else if hash(x as u32 ^ self.seed, y as u32) < 0.010 {
                    let bright = hash(x as u32, slow.wrapping_add(y as u32 * 7)) > 0.3;
                    c = c.add(Rgb::WHITE, if bright { 0.7 } else { 0.35 } * (1.0 - v));
                }
            }
            c
        });
        // Cerros de polígonos: caras planas (la que mira al sol, un tono más clara) y un borde
        // de neón de un px. Los de atrás se pierden en la bruma; los de adelante, oscuros.
        let edge = self.grid_color().mix(MAGENTA, 0.5);
        for layer in 0..2u32 {
            let (body, rim) = if layer == 0 { (Rgb(0.17, 0.05, 0.26), 0.40) } else { (Rgb(0.07, 0.01, 0.12), 0.80) };
            let lit = body.mix(edge, 0.22);
            let top = |x: i32| (horizon - self.ridge(x as f32 + 0.5, w, h, layer)).round() as i32;
            let neon = body.mix(edge, rim + 0.2 * self.beat_glow());
            for x in 0..canvas.w as i32 {
                let t = top(x);
                let slope = self.ridge(x as f32 + 1.0, w, h, layer) - self.ridge(x as f32, w, h, layer);
                let face = if (slope < 0.0) == ((x as f32) < cx) { lit } else { body };
                for y in t..horizon as i32 {
                    canvas.solid(x, y, face);
                }
                // El borde baja (o sube) hasta la mitad del salto con cada vecina: unido.
                let e = t - 1;
                let (mut from, mut to) = (e, e);
                for n in [top(x - 1) - 1, top(x + 1) - 1] {
                    from = from.min(e + (n - e) / 2);
                    to = to.max(e + (n - e) / 2);
                }
                for y in from..=to.min(horizon as i32 - 1) {
                    canvas.solid(x, y, neon);
                }
            }
        }
        // El piso: líneas de un px; las de lado, hasta que quedarían a menos de 2,5 px entre
        // sí. Más allá, la bruma del horizonte en tres escalones, y en el horizonte mismo una
        // línea encendida.
        let focus = h * 0.9;
        let color = self.grid_color();
        let glow = 0.55 + 0.45 * self.beat_glow() + 0.4 * flash;
        let along = |dy: f32| focus / dy.max(0.01) / (CELL * 2.0) + self.shown;
        let far = (1.25 * focus / CELL).sqrt();
        let mist = Rgb(0.95, 0.35, 0.60).mix(color, 0.3);
        let ground = |x: i32, level: f32, line: f32| {
            // Bajo el sol las líneas van más claras: su reflejo.
            let off = (x as f32 + 0.5 - cx).abs();
            let near = if off < r * 0.25 { 2.0 } else if off < r * 0.6 { 1.0 } else { 0.0 };
            Rgb(0.04, 0.01, 0.08).add(mist, 0.11 * level).add(color.add(Rgb(1.0, 0.75, 0.85), 0.15 * near), line * glow)
        };
        for y in horizon as i32..h as i32 {
            let dy = y as f32 - horizon + 0.5;
            let level = if dy < far * 0.25 {
                3.0
            } else if dy < far * 0.55 {
                2.0
            } else if dy < far {
                1.0
            } else {
                0.0
            };
            let row_line = dy < 1.0 || (2.0 * CELL * dy * dy / focus >= 2.5 && crosses(along(dy - 0.5), along(dy + 0.5)));
            for x in 0..canvas.w as i32 {
                canvas.solid(x, y, ground(x, level, if row_line { 1.0 } else { 0.0 }));
            }
            // Las líneas hacia el fondo, unidas fila con fila. Cada una pisa más px por fila
            // mientras más tendida va; cuando quedarían muy juntas para lo que pisan, solo una
            // de cada dos (y así), y se van apagando en la bruma.
            let gap = CELL * dy;
            let n = ((w / 2.0) / gap).ceil() as i32 + 1;
            for n in -n..=n {
                let tread = (n as f32 * CELL).abs().max(1.0);
                let mut every = 1;
                while (every as f32) * gap < 3.0 * tread && every < 64 {
                    every *= 2;
                }
                if n % every != 0 {
                    continue;
                }
                let (from, to) = line_run(w / 2.0 + n as f32 * CELL * (dy - 0.5), w / 2.0 + n as f32 * CELL * (dy + 0.5));
                for x in from.max(0)..=to.min(canvas.w as i32 - 1) {
                    canvas.solid(x, y, ground(x, level, 1.0 - 0.25 * level));
                }
            }
        }
        // Palmeras a los lados, meciéndose de a px con los graves.
        let time = (self.time * 8.0).floor() / 8.0;
        let sway = ((time * 0.7).sin() * 1.5 + (self.bands.bass.min(1.0) * 4.0).round() / 4.0 * 1.2).round();
        self.draw_palm(canvas, (w * 0.07).round(), -0.18, (h * 0.78).round(), sway);
        self.draw_palm(canvas, (w * 0.92).round(), 0.16, (h * 0.66).round(), (sway * 0.8).round());
        // Estrellas fugaces: cabeza y cola de px en tres tonos.
        for c in &self.comets {
            let fade = ((1.0 - c.age / 1.6).max(0.0) * 3.0).ceil() / 3.0;
            for k in 0..10 {
                let back = k as f32 * 0.012;
                let (x, y) = (((c.x - c.vx * back) * w).round(), ((c.y - c.vy * back) * h).round());
                if y < horizon {
                    canvas.paint(x as i32, y as i32, Rgb(1.0, 0.95, 1.0), fade * [1.0, 0.6, 0.3][(k * 3 / 10).min(2)]);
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
        assert!(crosses(2.9, 3.1));
        assert!(crosses(4.2, 2.8));
        assert!(!crosses(3.1, 3.9));
    }

    #[test]
    fn steep_grid_lines_stay_joined() {
        // Fila tras fila, cada tramo empieza junto a donde terminó el anterior: sin huecos ni
        // px repetidos, sea la línea casi derecha o muy tendida.
        // Como en el piso: pendientes de a `CELL`, bordes de fila en medios px exactos.
        for slope in [0.25, 0.75, 1.0, 1.75, 4.25] {
            let mut last: Option<(i32, i32)> = None;
            for k in 0..30 {
                let edge = |k: i32| 7.5 + slope * k as f32;
                let (a, b) = line_run(edge(k), edge(k + 1));
                assert!(b >= a);
                if let Some((_, prev)) = last {
                    assert!((0..=1).contains(&(a - prev)), "pendiente {slope}, fila {k}: {a} tras {prev}");
                }
                last = Some((a, b));
            }
        }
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

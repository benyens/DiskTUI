//! Escena "fondo del mar": medusas que laten con el bombo en un fondo marino.
//!
//! Aparecen medusas a medida que avanza la canción; cada bombo las hace contraerse e
//! impulsarse hacia arriba. Los agudos sueltan burbujas, las algas se mecen con el pulso y
//! los clímax encienden todo con bioluminiscencia y hacen cruzar un cardumen. De día entra
//! luz desde la superficie; de noche, solo brillan los animales. El ánimo de la canción
//! decide cuánta luz hay y qué tan agitada está el agua ([`Scenery`], sin dibujar su cielo).
//!
//! Dibujada como pixel art (método pixelcore): el agua en franjas que oscurecen con la
//! profundidad, un arrecife lejano en neblina, rocas y corales con la luz de arriba en
//! escalones (y cáusticas que se corren a saltos), algas que se mecen de a px, y adelante
//! rocas oscuras que enmarcan. Lo lejano se funde con el color del agua a su altura.

use std::f32::consts::TAU;

use crate::analysis::Bands;
use crate::canvas::Canvas;
use crate::color::Rgb;
use crate::palette::Palette;
use crate::plant::{Rng, smoothstep};
use crate::scene::{Frame, Scene};
use crate::scenery::Scenery;

fn hash(a: u32, b: u32) -> f32 {
    let mut h = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA77).rotate_left(13);
    h ^= h >> 16;
    h = h.wrapping_mul(0x85EB_CA6B);
    h ^= h >> 13;
    h = h.wrapping_mul(0xC2B2_AE35);
    h ^= h >> 16;
    h as f32 / u32::MAX as f32
}

/// Ruido suave en una dimensión, 0..1.
fn noise(x: f32, seed: u32) -> f32 {
    let i = x.floor();
    let f = x - i;
    let f = f * f * (3.0 - 2.0 * f);
    let (a, b) = (hash(i as i32 as u32, seed), hash((i as i32 + 1) as u32, seed));
    a + (b - a) * f
}

/// Escalones de color, más finos en lo oscuro (en raíz cuadrada): 18 por canal.
fn posterize(c: Rgb) -> Rgb {
    let q = |v: f32| ((v.clamp(0.0, 1.0).sqrt() * 18.0).round() / 18.0).powi(2);
    Rgb(q(c.0), q(c.1), q(c.2))
}

/// Intensidades que siguen a la música, en escalones de 1/24.
fn held(v: f32) -> f32 {
    (v * 24.0).round() / 24.0
}

const MAX_JELLIES: usize = 6;
const MAX_BUBBLES: usize = 160;
const SCHOOL_TIME: f32 = 6.0;
/// Dónde empieza el fondo de arena, como fracción del alto.
const FLOOR: f32 = 0.87;
/// Franjas del agua, de la superficie al fondo.
const WATER_BANDS: f32 = 9.0;

const fn hex(c: u32) -> Rgb {
    Rgb(((c >> 16) & 0xff) as f32 / 255.0, ((c >> 8) & 0xff) as f32 / 255.0, (c & 0xff) as f32 / 255.0)
}

/// Rampas de oscuro a claro, con la luz del día; de noche se hunden en el color del agua.
const STONE: [Rgb; 4] = [hex(0x121a22), hex(0x223240), hex(0x3a5060), hex(0x5c7884)];
const SAND: [Rgb; 4] = [hex(0x3a3324), hex(0x5c5036), hex(0x857450), hex(0xb09c6c)];
const KELP: [Rgb; 4] = [hex(0x0f2a1c), hex(0x1c4428), hex(0x2e6634), hex(0x4c8a44)];

struct Jelly {
    /// Posición como fracción del ancho y del alto; `y` = 0 arriba.
    x: f32,
    y: f32,
    vy: f32,
    size: f32,
    /// Avance de la canción en que aparece.
    birth: f32,
    /// Contracción: 1 recién latió, baja a 0.
    squeeze: f32,
    hue: f32,
    drift: f32,
}

/// Una roca del fondo: un montículo de borde irregular, cada una con su receta.
struct Rock {
    x: f32,
    /// Medio ancho como fracción del ancho; alto como fracción del alto.
    width: f32,
    height: f32,
    seed: u32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CoralKind {
    /// Ramas que se abren, con las puntas claras.
    Branch,
    /// Cúpula con surcos.
    Brain,
    /// Tubos con la boca oscura.
    Tube,
    /// Tentáculos cortos que se mecen con el pulso (y brillan de noche).
    Anemone,
}

struct Coral {
    x: f32,
    kind: CoralKind,
    size: f32,
    /// Qué color de la carátula usa.
    role: u8,
    seed: u32,
}

struct Bubble {
    x: f32,
    y: f32,
    speed: f32,
    wobble: f32,
}

pub struct Reef {
    pub scenery: Scenery,
    rng: Rng,
    time: f32,
    progress: f32,
    bands: Bands,
    jellies: Vec<Jelly>,
    bubbles: Vec<Bubble>,
    glow: f32,
    beat_pulse: f32,
    /// Cardumen cruzando: tiempo transcurrido desde el clímax.
    school: Option<f32>,
    school_dir: f32,
    /// Canción nueva: las medusas bajan y se apagan.
    sinking: Option<f32>,
    weeds: Vec<(f32, f32)>,
    rocks: Vec<Rock>,
    corals: Vec<Coral>,
}

impl Reef {
    pub fn new(seed: u64) -> Self {
        let mut scenery = Scenery::new(seed ^ 0x2EEF_0001);
        scenery.bare = true;
        let mut reef = Reef {
            scenery,
            rng: Rng::new(seed ^ 0x00DE_E9A5),
            time: 0.0,
            progress: 0.0,
            bands: Bands::default(),
            jellies: Vec::new(),
            bubbles: Vec::new(),
            glow: 0.0,
            beat_pulse: 0.0,
            school: None,
            school_dir: 1.0,
            sinking: None,
            weeds: Vec::new(),
            rocks: Vec::new(),
            corals: Vec::new(),
        };
        reef.populate();
        reef
    }

    fn populate(&mut self) {
        let rng = &mut self.rng;
        self.jellies = (0..MAX_JELLIES)
            .map(|i| Jelly {
                x: rng.range(0.12, 0.88),
                y: rng.range(0.35, 0.75),
                vy: 0.0,
                size: if i == 0 { 1.25 } else { rng.range(0.6, 1.05) },
                birth: if i == 0 { 0.0 } else { 0.05 + 0.55 * i as f32 / MAX_JELLIES as f32 + rng.range(-0.04, 0.04) },
                squeeze: 0.0,
                hue: rng.next(),
                drift: rng.range(0.0, TAU),
            })
            .collect();
        self.weeds = (0..14).map(|_| (rng.range(0.02, 0.98), rng.range(0.10, 0.30))).collect();
        self.rocks = (0..5)
            .map(|i| Rock {
                x: (i as f32 + rng.range(0.15, 0.85)) / 5.0,
                width: rng.range(0.05, 0.10),
                height: rng.range(0.05, 0.11),
                seed: (rng.next() * 1e6) as u32,
            })
            .collect();
        let kinds = [CoralKind::Branch, CoralKind::Brain, CoralKind::Tube, CoralKind::Anemone];
        self.corals = (0..10)
            .map(|i| Coral {
                x: (i as f32 + rng.range(0.1, 0.9)) / 10.0,
                kind: kinds[(rng.next() * 4.0) as usize % 4],
                size: rng.range(0.7, 1.3),
                role: (rng.next() * 3.0) as u8,
                seed: (rng.next() * 1e6) as u32,
            })
            .collect();
        self.bubbles.clear();
    }

    fn presence(&self) -> f32 {
        self.sinking.map(|t| 1.0 - smoothstep(0.0, 1.0, t)).unwrap_or(1.0)
    }

    /// Medusas que ya aparecieron, para las pruebas.
    #[cfg(test)]
    fn visible(&self) -> usize {
        self.jellies.iter().filter(|j| self.progress >= j.birth).count()
    }

    fn advance(&mut self, f: &Frame) {
        let (dt, b) = (f.dt, f.bands);
        self.time += dt;
        self.bands = *b;
        self.beat_pulse = (self.beat_pulse * (-dt / 0.3).exp()).max(if b.beat { 1.0 } else { 0.0 });
        self.glow = (self.glow * (-dt / 2.2).exp()).max(if b.climax { 1.0 } else { 0.0 });

        if let Some(t) = &mut self.sinking {
            *t += dt / 1.4;
            if *t >= 1.0 {
                self.sinking = None;
                self.progress = 0.0;
                self.populate();
            }
        } else if let Some(p) = f.progress {
            self.progress = p;
        } else if f.playing {
            self.progress = (self.progress + dt / f.song_len.max(1.0)).min(1.0);
        }

        let storm = self.scenery.atmosphere().storm;
        let progress = self.progress;
        let time = self.time;
        let sinking = self.sinking.is_some();
        for (i, j) in self.jellies.iter_mut().enumerate() {
            if progress < j.birth {
                continue;
            }
            // Cada bombo (o un pulso, si no hay bombo) las hace contraerse e impulsarse.
            let hit = b.kick || (b.beat && i % 2 == 1);
            if hit && f.playing && j.squeeze < 0.5 {
                j.squeeze = 1.0;
                j.vy -= 0.07 * (0.6 + 0.6 * b.bass) / j.size.max(0.5);
            }
            j.squeeze *= (-dt / 0.28).exp();
            // Se hunden despacio; al irse la canción, más rápido.
            j.vy += dt * if sinking { 0.25 } else { 0.035 };
            j.vy *= 1.0 - 1.2 * dt;
            j.y += j.vy * dt;
            j.x += dt * (0.010 * (time * 0.3 + j.drift).sin() + 0.02 * storm * (time * 0.7 + j.drift).cos());
            // Cada una tiene su techo: no se juntan todas en una fila bajo la superficie.
            let ceiling = if i == 0 { 0.24 } else { 0.24 + 0.22 * j.drift / TAU };
            if j.y < ceiling {
                j.y = ceiling;
                j.vy = j.vy.abs() * 0.3;
            }
            // Sin música no se hunden más allá del fondo.
            j.y = j.y.min(if sinking { 1.2 } else { 0.78 });
            j.x = j.x.rem_euclid(1.0);
        }

        // Burbujas: con los agudos, desde las algas y las medusas.
        let rate = (2.0 + 30.0 * b.treble + if b.hat { 8.0 } else { 0.0 }) * dt * self.presence();
        let mut count = rate as usize + usize::from(self.rng.next() < rate.fract());
        if b.climax {
            count += 25;
        }
        for _ in 0..count.min(MAX_BUBBLES.saturating_sub(self.bubbles.len())) {
            let x = if self.rng.next() < 0.5 { self.weeds[(self.rng.next() * self.weeds.len() as f32) as usize % self.weeds.len()].0 } else { self.rng.next() };
            self.bubbles.push(Bubble { x, y: self.rng.range(0.85, 1.0), speed: self.rng.range(0.08, 0.22), wobble: self.rng.range(0.0, TAU) });
        }
        for bub in &mut self.bubbles {
            bub.y -= bub.speed * dt;
            bub.x += 0.004 * (time * 3.0 + bub.wobble).sin() * dt * 10.0;
        }
        self.bubbles.retain(|bub| bub.y > 0.0);

        if b.climax {
            self.school = Some(0.0);
            self.school_dir = if self.rng.next() < 0.5 { 1.0 } else { -1.0 };
        }
        if let Some(t) = &mut self.school {
            *t += dt;
            if *t > SCHOOL_TIME {
                self.school = None;
            }
        }

        self.scenery.update(dt, b, Some(self.progress), f.playing, 1.0, &[]);
    }

    /// El agua de este cuadro: colores, luz y dónde está el fondo.
    fn sea(&self, h: f32, pal: &Palette) -> Sea {
        let atm = self.scenery.atmosphere();
        let day = (atm.daylight * 4.0).round() / 4.0;
        let light = day * (1.0 - 0.6 * atm.storm) + 0.15 * atm.moon * (1.0 - day);
        Sea {
            top: Rgb(0.02, 0.06, 0.14).mix(Rgb(0.10, 0.45, 0.62), day).mix(pal.bg_top, 0.10),
            deep: Rgb(0.00, 0.01, 0.04).mix(Rgb(0.02, 0.14, 0.28), day),
            h,
            floor: (h * FLOOR).round(),
            light: (light * 4.0).round() / 4.0,
            night: 1.0 - day,
            t: (self.time * 8.0).floor() / 8.0,
            glow: held(self.glow),
            tint: pal.petal.scale(0.25),
        }
    }

    /// Dónde está la arena en `x` (px): ondula apenas.
    fn ground(&self, x: f32, sea: &Sea) -> f32 {
        sea.floor + (2.0 * noise(x * 0.04, 77)).round()
    }

    /// Lo alto de una roca en `x`, si la roca está ahí.
    fn rock_top(&self, r: &Rock, x: f32, w: f32, sea: &Sea) -> Option<f32> {
        let (cx, rw) = (r.x * w, (r.width * w).max(2.0));
        let u = (x - cx) / rw;
        if u.abs() >= 1.0 {
            return None;
        }
        let bump = 0.85 + 0.3 * noise(x * 0.2, r.seed);
        Some((self.ground(x, sea) + 1.0 - r.height * sea.h * (1.0 - u * u).sqrt() * bump).round())
    }

    /// Dónde se apoya algo en `x`: arriba de la roca que haya, o en la arena.
    fn support(&self, x: f32, w: f32, sea: &Sea) -> f32 {
        self.rocks.iter().filter_map(|r| self.rock_top(r, x, w, sea)).fold(self.ground(x, sea), f32::min)
    }

    /// El agua en franjas que oscurecen con la profundidad; los rayos de luz desde la
    /// superficie, franjas inclinadas en escalones que se mecen a saltos; arriba, la
    /// superficie ondulada con su borde encendido.
    fn draw_water(&self, canvas: &mut Canvas, sea: &Sea, pal: &Palette) {
        let (w, h) = (canvas.w as f32, canvas.px_h() as f32);
        let atm = self.scenery.atmosphere();
        canvas.clear(|x, y| {
            let row = (y as f32 / sea.floor.max(1.0) * WATER_BANDS).floor();
            let seam = (1.2 * (x as f32 * 0.08 + row * 2.1).sin()).round();
            sea.water(y as f32 + seam)
        });
        if sea.light > 0.02 {
            let flicker = if atm.storm > 0.3 && (sea.t * 7.0).sin() > 0.3 { 0.5 } else { 1.0 };
            let ray = Rgb(0.85, 0.95, 1.0).mix(pal.petal_light, 0.15);
            for y in 0..sea.floor as i32 {
                let v = y as f32 / h;
                for x in 0..canvas.w as i32 {
                    let slant = x as f32 / w + v * 0.25;
                    let rays = (slant * 9.0 + (sea.t * 0.25).sin() * 0.6).sin() * (slant * 23.0 - sea.t * 0.4).sin();
                    let k = smoothstep(0.35, 1.0, rays) * (1.0 - v).powf(1.6) * 0.18 * sea.light * flicker;
                    let k = (k / 0.035).floor() * 0.035;
                    if k > 0.0 {
                        canvas.glow(x, y, ray, k);
                    }
                }
            }
        }
        let ripple = 0.6 + 2.0 * atm.wind + 2.0 * atm.storm;
        let surface = sea.top.mix(Rgb(0.7, 0.85, 0.95), 0.18 + 0.3 * sea.light);
        let edge = surface.mix(Rgb::WHITE, 0.1 + 0.25 * sea.light);
        for x in 0..canvas.w as i32 {
            let y = (1.0 + ripple * 0.5 * (1.0 + (x as f32 * 0.21 + sea.t * 1.7).sin())).round() as i32;
            for yy in 0..y {
                canvas.blend(x, yy, surface, 1.0);
            }
            canvas.blend(x, y, edge, 1.0);
        }
    }

    /// El arrecife lejano: siluetas de roca con agujas, casi del color del agua; la cresta,
    /// un tono más clara (le da la luz de arriba).
    fn draw_far_reef(&self, canvas: &mut Canvas, sea: &Sea) {
        let seed = self.rocks.first().map(|r| r.seed).unwrap_or(1);
        for x in 0..canvas.w as i32 {
            let xf = x as f32;
            let spire = ((noise(xf * 0.09, seed + 3) - 0.62) * 2.6).max(0.0);
            let top = (sea.floor - sea.h * (0.07 + 0.11 * noise(xf * 0.025, seed) + 0.14 * spire)).round() as i32;
            for y in top.max(0)..=sea.floor as i32 {
                canvas.blend(x, y, sea.lit(&STONE, if y == top { 2 } else { 1 }, y as f32, 0.62), 1.0);
            }
        }
    }

    /// La arena con sus ondas y las rocas del fondo: arriba la luz (y las cáusticas, que se
    /// corren a saltos), del lado de la sombra un escalón menos, y una fila de contacto oscura.
    fn draw_floor(&self, canvas: &mut Canvas, sea: &Sea) {
        let w = canvas.w as f32;
        let ph = canvas.px_h() as i32;
        for x in 0..canvas.w as i32 {
            let g = self.ground(x as f32, sea) as i32;
            for y in g..ph {
                let depth = y - g;
                let ripple = (y + (1.5 * (x as f32 * 0.23).sin()).round() as i32).rem_euclid(4) == 0;
                let mut i = if depth == 0 { 3 } else if depth < 3 { 2 } else { 1 };
                if ripple && depth > 0 {
                    i -= 1;
                }
                if depth < 6 && sea.caustic(x as f32, y as f32) {
                    i += 1;
                }
                canvas.blend(x, y, sea.lit(&SAND, i, y as f32, 0.12), 1.0);
            }
        }
        for r in &self.rocks {
            let (cx, rw) = (r.x * w, (r.width * w).max(2.0));
            for x in (cx - rw).floor() as i32..=(cx + rw).ceil() as i32 {
                let Some(top) = self.rock_top(r, x as f32, w, sea) else { continue };
                let (top, bottom) = (top as i32, self.ground(x as f32, sea) as i32 + 1);
                let shade = (x as f32 - cx) / rw > 0.5;
                for y in top..=bottom {
                    let from_top = y - top;
                    let mut i = if from_top < 2 { 3 } else if y * 2 < top + bottom { 2 } else { 1 };
                    if shade && from_top >= 2 {
                        i -= 1;
                    }
                    if from_top < 3 && sea.caustic(x as f32, y as f32) {
                        i = 3;
                    }
                    if y == bottom {
                        i = 0;
                    }
                    canvas.blend(x, y, sea.lit(&STONE, i, y as f32, 0.15), 1.0);
                }
            }
        }
    }

    /// Algas: un tallo de un px con hojas de dos px a los lados y la punta encendida; se
    /// mecen de a px con el pulso. Una de cada tres, más atrás, con más neblina.
    fn draw_kelp(&self, canvas: &mut Canvas, sea: &Sea, pal: &Palette) {
        let w = canvas.w as f32;
        let atm = self.scenery.atmosphere();
        let sway = held(0.6 + 0.8 * self.bands.level + 1.2 * atm.wind);
        let beat = held(self.beat_pulse);
        let grow = 0.6 + 0.4 * smoothstep(0.0, 0.3, self.progress);
        for (i, (x, tall)) in self.weeds.iter().enumerate() {
            let haze = if i % 3 == 0 { 0.45 } else { 0.1 };
            let tone = |k: usize, y: f32| sea.lit(&KELP, k, y, haze).mix(pal.leaf.scale(0.5 + 0.5 * sea.light), 0.2);
            let base = self.support(x * w, w, sea);
            let height = (tall * sea.h * grow * 1.5).round().max(3.0) as i32;
            for s in 0..height {
                let t = s as f32 / height as f32;
                let bend = (sway * t * t * ((sea.t * 1.3 + i as f32).sin() * 3.0 + beat * 1.5)).round() as i32;
                let (px, py) = ((x * w).round() as i32 + bend, base as i32 - s);
                canvas.blend(px, py, tone(if s >= height - 2 { 3 } else { 1 }, py as f32), 1.0);
                if s % 3 == 1 && s > 2 && s < height - 2 {
                    let side = if (s / 3) % 2 == 0 { 1 } else { -1 };
                    let leaf = tone(2, py as f32);
                    canvas.blend(px + side, py, leaf, 1.0);
                    canvas.blend(px + 2 * side, py, leaf, 1.0);
                    canvas.blend(px + 2 * side, py - 1, leaf, 1.0);
                }
            }
        }
    }

    /// Corales de la carátula, sobre las rocas o la arena: ramas, cerebros, tubos y anémonas.
    /// Lo de arriba recibe la luz; de noche, las puntas de las anémonas brillan con el pulso.
    fn draw_corals(&self, canvas: &mut Canvas, sea: &Sea, pal: &Palette) {
        let w = canvas.w as f32;
        let beat = held(self.beat_pulse);
        let shine = pal.accent.mix(Rgb::WHITE, 0.35);
        for c in &self.corals {
            let x = (c.x * w).round();
            let base = self.support(x, w, sea);
            let color = [pal.petal, pal.accent, pal.petal_light][c.role as usize % 3];
            let tone = |k: f32, y: f32| color.scale(k * (0.3 + 0.7 * sea.light)).mix(sea.water(y), 0.12);
            let (xi, bi) = (x as i32, base as i32);
            let size = c.size * sea.h;
            match c.kind {
                CoralKind::Branch => {
                    let n = 3 + (hash(c.seed, 1) * 3.0) as i32;
                    let tall = (size * 0.14).round().max(3.0);
                    for b in 0..n {
                        let lean = (b as f32 - (n - 1) as f32 / 2.0) * 0.5 + (hash(c.seed, b as u32 + 5) - 0.5) * 0.4;
                        let len = (tall * (0.65 + 0.35 * hash(c.seed, b as u32 + 9))).round().max(2.0) as i32;
                        for s in 0..len {
                            let t = s as f32 / len as f32;
                            let px = xi + (lean * s as f32 * (0.4 + 0.6 * t)).round() as i32;
                            let k = if s == len - 1 { 1.15 } else if t < 0.4 { 0.6 } else { 0.85 };
                            canvas.blend(px, bi - s, tone(k, (bi - s) as f32), 1.0);
                        }
                    }
                }
                CoralKind::Brain => {
                    let rx = (size * 0.045).round().max(2.0);
                    let ry = (rx * 0.7).round().max(2.0);
                    for dy in -(ry as i32)..=0 {
                        for dx in -(rx as i32)..=rx as i32 {
                            let (u, v) = (dx as f32 / rx, dy as f32 / ry);
                            if u * u + v * v > 1.05 {
                                continue;
                            }
                            let groove = (dx + 2 * dy).rem_euclid(3) == 0;
                            let k = if v < -0.6 { 1.1 } else if groove { 0.55 } else { 0.85 };
                            canvas.blend(xi + dx, bi + dy, tone(k, (bi + dy) as f32), 1.0);
                        }
                    }
                }
                CoralKind::Tube => {
                    let n = 2 + (hash(c.seed, 2) * 3.0) as i32;
                    for k in 0..n {
                        let tx = xi + k * 3 - n * 3 / 2;
                        let tall = (size * (0.05 + 0.05 * hash(c.seed, k as u32 + 3))).round().max(3.0) as i32;
                        for s in 0..tall {
                            let (y, mouth) = (bi - s, s == tall - 1);
                            canvas.blend(tx, y, tone(if mouth { 0.35 } else { 0.95 }, y as f32), 1.0);
                            canvas.blend(tx + 1, y, tone(if mouth { 0.8 } else { 0.65 }, y as f32), 1.0);
                        }
                    }
                }
                CoralKind::Anemone => {
                    for dx in -1..=1 {
                        canvas.blend(xi + dx, bi, tone(0.55, base), 1.0);
                        canvas.blend(xi + dx, bi - 1, tone(0.7, base), 1.0);
                    }
                    let n = 5 + (hash(c.seed, 4) * 3.0) as i32;
                    let sway = (beat * 1.5 + (sea.t * 2.0 + c.seed as f32).sin()).round() as i32;
                    for k in 0..n {
                        let ox = k - n / 2;
                        let len = 2 + (hash(c.seed, k as u32 + 11) * 3.0) as i32;
                        for s in 0..len {
                            let bend = if s * 2 >= len { sway * ox.signum().max(0) + sway.min(0) * (ox < 0) as i32 } else { 0 };
                            let (px, py) = (xi + ox / 2 + bend, bi - 2 - s);
                            let tip = s == len - 1;
                            let c = if tip && sea.night > 0.5 && beat > 0.4 { shine } else { tone(if tip { 1.15 } else { 0.8 }, py as f32) };
                            canvas.blend(px, py, c, 1.0);
                        }
                    }
                }
            }
        }
    }

    /// Burbujas: las grandes (que suben más rápido) en un cuadro de 2×2 con brillo arriba a la
    /// izquierda; las chicas, de un px.
    fn draw_bubbles(&self, canvas: &mut Canvas, sea: &Sea) {
        let (w, h) = (canvas.w as f32, sea.h);
        let k = (self.presence() * 3.0).ceil() / 3.0;
        let light = Rgb(0.80, 0.92, 1.0);
        for b in &self.bubbles {
            let (x, y) = ((b.x * w).round() as i32, (b.y * h).round() as i32);
            if b.speed > 0.17 {
                canvas.blend(x, y, Rgb::WHITE.mix(light, 0.3), 0.8 * k);
                canvas.blend(x + 1, y, light, 0.6 * k);
                canvas.blend(x, y + 1, light, 0.6 * k);
                canvas.blend(x + 1, y + 1, light.scale(0.8), 0.45 * k);
            } else {
                canvas.blend(x, y, light, 0.7 * k);
            }
        }
    }

    /// Una medusa en px: la campana en cuatro tonos (borde de abajo oscuro, brillo arriba,
    /// órganos adentro) con un volado debajo, tentáculos que ondulan de a px y se apagan en
    /// tres pasos, y de noche o en los clímax un halo en dos anillos.
    fn draw_jelly(&self, canvas: &mut Canvas, j: &Jelly, sea: &Sea, pal: &Palette) {
        let (w, h) = (canvas.w as f32, sea.h);
        let k = self.presence() * smoothstep(j.birth, j.birth + 0.03, self.progress);
        if k < 0.02 {
            return;
        }
        let k = (k * 4.0).ceil() / 4.0;
        let (cx, cy) = ((j.x * w).round() as i32, (j.y * h).round() as i32);
        let r = (h * 0.075 * j.size).max(2.0);
        let rx = (r * 1.6 * (1.0 - 0.25 * j.squeeze)).round().max(2.0);
        let ry = (r * (1.0 + 0.20 * j.squeeze)).round().max(2.0);
        let body = pal.petal.mix(pal.petal_light, j.hue * 0.6).mix(pal.accent, 0.15 * j.hue);
        let lum = held(0.35 + 0.65 * sea.night + 0.6 * sea.glow + 0.3 * j.squeeze);
        let lift = 0.6 + 0.4 * lum.min(1.2);
        let ramp = [body.scale(0.45 * lift), body.scale(0.7 * lift), body.scale(0.95 * lift), body.mix(Rgb::WHITE, 0.35).scale(lift)];

        // Halo: dos anillos, solo de noche o en los clímax.
        let halo = held(k * 0.12 * (sea.night + 0.8 * sea.glow) * lum.min(1.2));
        if halo > 0.02 {
            for (scale, amount) in [(2.0, 0.5), (1.5, 1.0)] {
                let (hx, hy) = (rx * scale, ry * scale * 1.3);
                for dy in -(hy as i32)..=hy as i32 {
                    for dx in -(hx as i32)..=hx as i32 {
                        let (u, v) = (dx as f32 / hx, dy as f32 / hy);
                        if u * u + v * v <= 1.0 {
                            canvas.glow(cx + dx, cy + dy, body, halo * amount * 0.5);
                        }
                    }
                }
            }
        }

        let alpha = 0.85 * k;
        for dy in -(ry as i32)..=0 {
            for dx in -(rx as i32)..=rx as i32 {
                let (u, v) = (dx as f32 / rx, dy as f32 / ry);
                let d = u * u + v * v;
                if d > 1.0 + 0.5 / rx {
                    continue;
                }
                let organ = (0.15..0.5).contains(&u.abs()) && (-0.55..-0.15).contains(&v);
                let i = if dy == 0 || d > 0.78 {
                    1
                } else if v < -0.55 && u < 0.15 {
                    3
                } else if organ {
                    1
                } else {
                    2
                };
                canvas.blend(cx + dx, cy + dy, ramp[if dy == 0 { 0 } else { i }], alpha);
            }
        }
        // Volado: festones de dos px debajo del borde.
        for dx in -(rx as i32)..=rx as i32 {
            if (dx + rx as i32).div_euclid(2) % 2 == 0 {
                canvas.blend(cx + dx, cy + 1, ramp[1], alpha);
            }
        }
        // Tentáculos.
        let n = ((rx / 2.0) as i32).clamp(2, 5);
        let trail = (r * (3.0 + 1.5 * (j.vy.min(0.0) * -10.0).min(1.0))).round().max(2.0) as i32;
        let thread = body.mix(Rgb::WHITE, 0.25);
        for s in 0..n {
            let base = cx as f32 + (s as f32 - (n - 1) as f32 / 2.0) / (n - 1).max(1) as f32 * rx * 1.4;
            for q in 0..trail {
                let f = q as f32 / trail as f32;
                let wave = ((f * 5.0 - sea.t * 2.5 + s as f32 + j.drift).sin() * r * 0.35 * f).round();
                canvas.blend((base + wave) as i32, cy + 2 + q, thread, [0.8, 0.55, 0.3][((f * 3.0) as usize).min(2)] * k);
            }
        }
    }

    /// Cardumen en los clímax: peces de cuatro px (cabeza clara, cuerpo, cola que aletea).
    fn draw_school(&self, canvas: &mut Canvas, pal: &Palette) {
        let Some(t) = self.school else { return };
        let (w, h) = (canvas.w as f32, canvas.px_h() as f32);
        let across = t / SCHOOL_TIME;
        let silver = pal.accent.mix(Rgb::WHITE, 0.6);
        let dir = self.school_dir as i32;
        for i in 0..28 {
            let (a, b) = ((i * 37 % 100) as f32 / 100.0, (i * 61 % 100) as f32 / 100.0);
            let lead = across * 1.4 - 0.2 - a * 0.25;
            let x = (if dir > 0 { lead } else { 1.0 - lead } * w).round() as i32;
            let y = (h * (0.35 + 0.25 * b + 0.04 * (t * 3.0 + a * 6.0).sin())).round() as i32;
            let flap = if (t * 8.0 + a * 9.0).sin() > 0.0 { 1 } else { -1 };
            canvas.blend(x, y, silver.mix(Rgb::WHITE, 0.4), 1.0);
            canvas.blend(x - dir, y, silver, 1.0);
            canvas.blend(x - 2 * dir, y, silver.scale(0.8), 1.0);
            canvas.blend(x - 3 * dir, y + flap, silver.scale(0.62), 1.0);
        }
    }

    /// Adelante, enmarcando: rocas casi negras en las esquinas de abajo, con un px de luz en
    /// la cresta, y dos algas grandes en sombra que se mecen.
    fn draw_front(&self, canvas: &mut Canvas, sea: &Sea) {
        let (w, h) = (canvas.w as f32, sea.h);
        let dark = STONE[0].mix(sea.deep, 0.35);
        let lit = sea.lit(&STONE, 1, h, 0.0);
        for (cx, rw, rh, seed) in [(-0.02 * w, 0.14 * w, 0.17 * h, 91u32), (1.03 * w, 0.12 * w, 0.23 * h, 92)] {
            for x in (cx - rw).floor() as i32..=(cx + rw).ceil() as i32 {
                let u = (x as f32 - cx) / rw;
                if u.abs() >= 1.0 {
                    continue;
                }
                let top = (h - rh * (1.0 - u * u).sqrt() * (0.85 + 0.3 * noise(x as f32 * 0.15, seed))).round() as i32;
                for y in top..h as i32 {
                    canvas.blend(x, y, if y == top { lit } else { dark }, 1.0);
                }
            }
        }
        let shadow = KELP[0].mix(sea.deep, 0.4);
        let sway = held(0.6 + 0.8 * self.bands.level);
        for (i, (x, tall)) in [(0.05f32, 0.62f32), (0.95, 0.5)].into_iter().enumerate() {
            let height = (tall * h).round() as i32;
            for s in 0..height {
                let t = s as f32 / height as f32;
                let bend = (sway * t * t * (sea.t * 0.9 + i as f32 * 2.0).sin() * 3.0).round() as i32;
                let (px, py) = ((x * w).round() as i32 + bend, h as i32 - 1 - s);
                canvas.blend(px, py, shadow, 1.0);
                canvas.blend(px + 1, py, shadow, 1.0);
                if s % 4 == 2 && s < height - 2 {
                    let side = if (s / 4) % 2 == 0 { 1 } else { -1 };
                    let leaf = if side > 0 { px + 2 } else { px - 1 };
                    canvas.blend(leaf, py, shadow, 1.0);
                    canvas.blend(leaf + side, py - 1, shadow, 1.0);
                    canvas.blend(leaf, py - 1, shadow, 1.0);
                }
            }
        }
    }
}

/// El agua de un cuadro.
struct Sea {
    top: Rgb,
    deep: Rgb,
    h: f32,
    /// Fila donde empieza el fondo.
    floor: f32,
    /// Luz que entra desde la superficie, en cuartos: 1 de día, casi nada de noche.
    light: f32,
    night: f32,
    /// Tiempo a saltos de 1/8 s.
    t: f32,
    /// Bioluminiscencia de los clímax.
    glow: f32,
    tint: Rgb,
}

impl Sea {
    /// Color del agua en la fila `y`: franjas que oscurecen con la profundidad.
    fn water(&self, y: f32) -> Rgb {
        let band = (y / self.floor.max(1.0) * WATER_BANDS).floor().clamp(0.0, WATER_BANDS - 1.0);
        self.top.mix(self.deep, (band / (WATER_BANDS - 1.0)).powf(0.8)).add(self.tint, 0.04 * self.glow)
    }

    /// Un tono de una rampa del fondo con la luz de este cuadro, fundido con el agua en
    /// proporción `haze` (lo lejano casi no se distingue).
    fn lit(&self, ramp: &[Rgb; 4], i: usize, y: f32, haze: f32) -> Rgb {
        ramp[i.min(3)].scale(0.25 + 0.75 * self.light).mix(self.water(y), haze)
    }

    /// ¿Cae una cáustica (la luz que el oleaje enfoca) en este px?
    fn caustic(&self, x: f32, y: f32) -> bool {
        if self.light < 0.3 {
            return false;
        }
        let p = (x * 0.31 + self.t * 1.1).sin() + (x * 0.13 - y * 0.5 + self.t * 0.7).sin() + ((x + y) * 0.21 - self.t * 0.9).sin();
        p.abs() < 0.28
    }
}

impl Scene for Reef {
    fn update(&mut self, frame: &Frame, _w: usize, _h: usize) {
        self.advance(frame);
    }

    fn draw(&self, canvas: &mut Canvas, pal: &Palette) {
        let (w, h) = (canvas.w as f32, canvas.px_h() as f32);
        if w < 2.0 || h < 4.0 {
            return;
        }
        let sea = self.sea(h, pal);
        self.draw_water(canvas, &sea, pal);
        self.draw_far_reef(canvas, &sea);
        self.draw_floor(canvas, &sea);
        self.draw_kelp(canvas, &sea, pal);
        self.draw_corals(canvas, &sea, pal);
        self.draw_bubbles(canvas, &sea);
        for j in &self.jellies {
            self.draw_jelly(canvas, j, &sea, pal);
        }
        self.draw_school(canvas, pal);
        self.draw_front(canvas, &sea);
        // Lo translúcido (medusas, halos, rayos) deja mezclas: todo a escalones fijos de color.
        for c in canvas.pixels_mut() {
            *c = posterize(*c);
        }
    }

    /// Un click suelta burbujas desde ahí.
    fn poke(&mut self, x: f32, y: f32) {
        for _ in 0..20.min(MAX_BUBBLES.saturating_sub(self.bubbles.len())) {
            self.bubbles.push(Bubble {
                x: x + self.rng.range(-0.02, 0.02),
                y: y + self.rng.range(-0.02, 0.02),
                speed: self.rng.range(0.10, 0.25),
                wobble: self.rng.range(0.0, TAU),
            });
        }
    }

    fn new_track(&mut self) {
        if self.sinking.is_none() {
            self.sinking = Some(0.0);
        }
        self.scenery.fade();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(bands: &Bands, progress: f32) -> Frame<'_> {
        Frame { dt: 1.0 / 60.0, bands, progress: Some(progress), song_len: 120.0, playing: true }
    }

    #[test]
    fn jellies_appear_with_the_song_and_rise_on_each_kick() {
        let mut reef = Reef::new(1);
        let quiet = Bands::default();
        reef.update(&frame(&quiet, 0.0), 120, 40);
        assert_eq!(reef.visible(), 1);
        reef.update(&frame(&quiet, 0.9), 120, 40);
        assert_eq!(reef.visible(), MAX_JELLIES);

        let before = reef.jellies[0].y;
        let kick = Bands { kick: true, bass: 0.9, ..Bands::default() };
        reef.update(&frame(&kick, 0.9), 120, 40);
        for _ in 0..30 {
            reef.update(&frame(&quiet, 0.9), 120, 40);
        }
        assert!(reef.jellies[0].y < before, "no subió con el bombo: {before} → {}", reef.jellies[0].y);
    }

    #[test]
    fn treble_makes_bubbles_and_climax_lights_up() {
        let mut reef = Reef::new(2);
        let bright = Bands { treble: 1.0, hat: true, ..Bands::default() };
        for _ in 0..60 {
            reef.update(&frame(&bright, 0.5), 120, 40);
        }
        let bubbles = reef.bubbles.len();
        assert!(bubbles > 20, "pocas burbujas: {bubbles}");
        reef.update(&frame(&Bands { climax: true, ..Bands::default() }, 0.5), 120, 40);
        assert!(reef.glow > 0.99 && reef.school.is_some());
        for _ in 0..(60.0 * 60.0) as usize {
            reef.update(&frame(&bright, 0.5), 120, 40);
        }
        assert!(reef.bubbles.len() <= MAX_BUBBLES);
    }

    #[test]
    fn draws_at_any_size() {
        let mut reef = Reef::new(3);
        let bands = Bands { bass: 0.8, treble: 0.7, level: 0.7, kick: true, beat: true, climax: true, ..Bands::default() };
        for _ in 0..30 {
            reef.update(&frame(&bands, 0.8), 80, 24);
        }
        for (w, h) in [(1, 1), (3, 2), (20, 5), (80, 24), (200, 60)] {
            let mut canvas = Canvas::new(w, h);
            reef.draw(&mut canvas, &Palette::default());
        }
    }
}

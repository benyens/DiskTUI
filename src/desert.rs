//! Escena "desierto": la vía láctea sobre las dunas, y una caravana que cruza.
//!
//! El cielo es una banda de estrellas y nubes de luz que lo cruza en diagonal, con su
//! centro más brillante y una franja oscura de polvo; la banda gira de a poco durante la
//! canción. Las dunas van en tres capas, con la ladera que mira a la luz más clara. Por la
//! cresta del medio camina una caravana de camellos guiada por una persona: los pasos van
//! al compás y el tempo pone la velocidad. En el clímax y a veces en los golpes, estrellas
//! fugaces. Abajo a la derecha, una carpa con luz.
//!
//! Las nubes de la vía láctea son "ruido de valores": una grilla de números al azar,
//! interpolada suave entre sus puntos, en dos tamaños sumados.
//!
//! Dibujada como pixel art (método pixelcore): la vía láctea en grupos de 2×2 px y en
//! escalones de luz, estrellas de un px (las fuertes en cruz), dunas en tres tonos por capa
//! con la cresta encendida, y la luz de la carpa sobre la arena en escalones.

use crate::analysis::Bands;
use crate::canvas::Canvas;
use crate::color::Rgb;
use crate::palette::Palette;
use crate::plant::{Rng, smoothstep};
use crate::scene::{Frame, Scene};
use crate::scenery::Scenery;

const MAX_COMETS: usize = 6;
const CAMELS: usize = 3;

fn hash(a: u32, b: u32) -> f32 {
    let mut h = a.wrapping_mul(0x9E37_79B1).wrapping_add(b.wrapping_mul(0x85EB_CA77)).wrapping_add(0x68E3_1DA4);
    h ^= h >> 16;
    h = h.wrapping_mul(0x85EB_CA6B);
    h ^= h >> 13;
    h = h.wrapping_mul(0xC2B2_AE35);
    h ^= h >> 16;
    h as f32 / u32::MAX as f32
}

/// Ruido de valores: números al azar en una grilla, interpolados suave. 0..1.
fn noise(x: f32, y: f32, seed: u32) -> f32 {
    let (ix, iy) = (x.floor(), y.floor());
    let (fx, fy) = (x - ix, y - iy);
    let (sx, sy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let at = |dx: i32, dy: i32| hash((ix as i32 + dx) as u32 ^ seed, (iy as i32 + dy) as u32);
    let top = at(0, 0) + (at(1, 0) - at(0, 0)) * sx;
    let bottom = at(0, 1) + (at(1, 1) - at(0, 1)) * sx;
    top + (bottom - top) * sy
}

/// Camello mirando a la derecha: `#` cuerpo. Las patas van aparte, para animarlas.
const CAMEL: [&str; 6] = ["..........##..", "....##....###.", "...####...##..", "..#######.##..", ".##########...", ".#########...."];
/// Dos posturas de patas, que se alternan con el paso.
const LEGS: [[&str; 3]; 2] = [[".#.#....#.#...", ".#.#....#.#...", ".#.#....#.#..."], ["..#.#..#...#..", ".#...#..#.#...", "#....#.#...#.."]];

struct Comet {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    age: f32,
}

pub struct Desert {
    pub scenery: Scenery,
    rng: Rng,
    time: f32,
    progress: f32,
    bands: Bands,
    /// Dónde va la caravana, en fracciones del ancho.
    walk: f32,
    comets: Vec<Comet>,
    /// Brillo extra de la vía láctea en el clímax.
    glow: f32,
    seed: u32,
}

impl Desert {
    pub fn new(seed: u64) -> Self {
        let mut scenery = Scenery::new(seed ^ 0xDE5E_0001);
        scenery.bare = true;
        let mut rng = Rng::new(seed ^ 0xDE5E_57A2);
        let seed = (rng.next() * 1e6) as u32;
        let walk = rng.next();
        Desert { scenery, rng, time: 0.0, progress: 0.0, bands: Bands::default(), walk, comets: Vec::new(), glow: 0.0, seed }
    }

    fn launch(&mut self, x: f32, y: f32) {
        if self.comets.len() < MAX_COMETS {
            let dir = if x > 0.5 { -1.0 } else { 1.0 };
            let speed = self.rng.range(0.4, 0.7);
            self.comets.push(Comet { x, y, vx: dir * speed, vy: speed * 0.3, age: 0.0 });
        }
    }

    fn advance(&mut self, f: &Frame) {
        let (dt, b) = (f.dt, f.bands);
        self.time += dt;
        self.bands = *b;
        if let Some(p) = f.progress {
            self.progress = p;
        } else if f.playing {
            self.progress = (self.progress + dt / f.song_len.max(1.0)).min(1.0);
        }
        self.glow *= (-dt / 2.0).exp();
        if f.playing {
            let tempo = if b.song.bpm > 0.0 { (b.song.bpm / 120.0).clamp(0.6, 1.5) } else { 1.0 };
            self.walk = (self.walk + dt * 0.008 * tempo) % 1.0;
            if b.climax {
                self.glow = 1.0;
                for _ in 0..3 {
                    let (x, y) = (self.rng.range(0.1, 0.9), self.rng.range(0.05, 0.35));
                    self.launch(x, y);
                }
            } else if b.beat && self.rng.next() < 0.04 {
                let (x, y) = (self.rng.range(0.1, 0.9), self.rng.range(0.05, 0.3));
                self.launch(x, y);
            }
        }
        for c in &mut self.comets {
            c.age += dt;
            c.x += c.vx * dt;
            c.y += c.vy * dt;
        }
        self.comets.retain(|c| c.age < 1.4);
        self.scenery.update(dt, b, Some(self.progress), f.playing, 1.0, &[]);
    }

    /// Altura (en fracción del alto) de la cresta de la duna `layer` en `x` (fracción del
    /// ancho), con `aspect` para que no se estiren en pantallas anchas.
    fn dune(&self, layer: usize, x: f32, aspect: f32) -> f32 {
        let u = x * aspect;
        let s = self.seed as f32 * 0.001 + layer as f32 * 1.7;
        let base = [0.66, 0.74, 0.86][layer];
        let amp = [0.07, 0.08, 0.06][layer];
        // Dunas: lomas anchas, con la cresta algo más aguda que el valle.
        let wave = (u * 2.4 + s).sin() * 0.55 + (u * 5.1 - s * 0.7).sin() * 0.3 + (u * 10.3 + s).sin() * 0.15;
        base - amp * (wave + 0.35 * wave.abs())
    }

    /// La vía láctea en el píxel (u, v), con u y v en "altos" (así no se deforma).
    fn milky_way(&self, u: f32, v: f32, aspect: f32, pal: &Palette) -> Rgb {
        // La banda cruza en diagonal y gira de a poco con la canción.
        let angle = -0.55 + 0.25 * self.progress;
        let (sin, cos) = angle.sin_cos();
        let (px, py) = (u - aspect * 0.5, v - 0.42);
        let along = px * cos + py * sin;
        let across = -px * sin + py * cos;
        let clouds = noise(along * 6.0, across * 6.0, self.seed) * 0.65 + noise(along * 15.0, across * 15.0, self.seed ^ 77) * 0.35;
        let width = 0.11 + 0.04 * (along * 3.0).sin();
        let band = (-(across / width).powi(2)).exp() * (0.55 + 0.6 * clouds);
        // Franja oscura de polvo, algo corrida del centro de la banda.
        let dust = (-((across - 0.015) / (width * 0.25)).powi(2)).exp() * smoothstep(0.35, 0.75, noise(along * 9.0, 3.0, self.seed ^ 5));
        // El centro de la galaxia: más ancho y más tibio en un tramo de la banda.
        let bulge = (-((along + 0.25) / 0.25).powi(2)).exp();
        let light = (band * (1.0 - 0.8 * dust)).max(0.0) * (0.8 + 0.6 * bulge) * (1.0 + 0.5 * self.glow);
        let warm = Rgb(0.95, 0.82, 0.62);
        let cool = Rgb(0.45, 0.50, 0.85).mix(pal.accent, 0.12);
        cool.mix(warm, bulge * 0.8).scale(0.5 * light)
    }
}

impl Scene for Desert {
    fn update(&mut self, frame: &Frame, _w: usize, _h: usize) {
        self.advance(frame);
    }

    fn draw(&self, canvas: &mut Canvas, pal: &Palette) {
        let (w, h) = (canvas.w as f32, canvas.px_h() as f32);
        if w < 2.0 || h < 2.0 {
            return;
        }
        let aspect = w / h;
        let slow = (self.time * 0.35) as u32;
        let fills = [Rgb(0.10, 0.09, 0.14), Rgb(0.07, 0.06, 0.09), Rgb(0.04, 0.035, 0.05)];
        let lit = [Rgb(0.08, 0.07, 0.10), Rgb(0.10, 0.08, 0.10), Rgb(0.09, 0.07, 0.07)];
        // Las crestas de las dunas, una vez por columna (no por píxel).
        let crests: Vec<[f32; 3]> = (0..=canvas.w).map(|x| std::array::from_fn(|layer| self.dune(layer, x as f32 / w, aspect) * h)).collect();
        let bands = 6.0;
        canvas.clear(|x, y| {
            let (fx, fy) = (x as f32, y as f32);
            // Dunas: la primera capa que tape este píxel, de adelante hacia atrás. Tres tonos:
            // la ladera que mira a la luz, la del medio y la de sombra; la cresta, encendida.
            for layer in (0..3).rev() {
                let crest = crests[x][layer].round();
                if fy >= crest {
                    // La luz y la sombra de cada ladera, en una franja bajo la cresta; más abajo,
                    // el tono del medio.
                    let facing = (crests[x][layer] - crests[x + 1][layer]) * 2.0;
                    let near = fy - crest < (h * 0.045).max(2.0);
                    let face = if !near { 0.45 } else if facing > 0.25 { 0.9 } else if facing < -0.25 { 0.15 } else { 0.45 };
                    let mut c = fills[layer].add(lit[layer], face);
                    if fy - crest < 1.0 {
                        c = c.add(Rgb(0.25, 0.22, 0.28), 0.5);
                    }
                    // Ondas de arena en la duna de adelante.
                    if layer == 2 && ((fx * 0.35 + fy * 1.3 + (fx * 0.05).sin() * 3.0).sin()) > 0.92 {
                        c = c.scale(1.25);
                    }
                    return c;
                }
            }
            // Cielo en franjas, con el resplandor tibio del horizonte en la última.
            let horizon = crests[x][0] / h;
            let row = (fy / (horizon * h) * bands).floor();
            let seam = (1.4 * (fx * 0.08 + row * 2.3).sin()).round();
            let band = (((fy + seam) / (horizon * h)) * bands).floor().clamp(0.0, bands - 1.0) / (bands - 1.0);
            let mut c = Rgb(0.01, 0.015, 0.04).mix(Rgb(0.06, 0.06, 0.12), band).add(Rgb(0.18, 0.10, 0.06), 0.3 * smoothstep(0.7, 1.0, band));
            // La vía láctea en grupos de 2×2 px.
            let (cx, cy) = ((x / 2 * 2) as f32 + 1.0, (y / 2 * 2) as f32 + 1.0);
            let galaxy = self.milky_way(cx / h, cy / h, aspect, pal);
            c = c.add(galaxy, 1.0);
            // Estrellas: más tupidas dentro de la banda; las más fuertes, de dos brillos.
            let density = 0.006 + 0.05 * (galaxy.0 * 2.0).min(1.0);
            let star = hash(x as u32 ^ self.seed, y as u32);
            if star < density {
                let twinkle = if hash(x as u32, slow.wrapping_add(y as u32 * 31)) < 0.2 { 0.6 } else { 1.0 };
                c = c.add(Rgb(0.95, 0.95, 1.0), if star < density * 0.3 { 0.85 } else { 0.4 } * twinkle);
            }
            c
        });
        // La vía láctea y el cielo a escalones fijos de color, antes de lo demás.
        for c in canvas.pixels_mut() {
            *c = c.posterize();
        }
        // Estrellas fugaces: cabeza y cola de px en tres tonos.
        for c in &self.comets {
            let fade = ((1.0 - c.age / 1.4).max(0.0) * 3.0).ceil() / 3.0;
            for k in (0..12).rev() {
                let back = k as f32 * 0.010;
                let tone = [1.0, 0.6, 0.3][(k * 3 / 12).min(2)];
                canvas.paint(((c.x - c.vx * back) * w).round() as i32, ((c.y - c.vy * back) * h).round() as i32, Rgb(1.0, 0.97, 0.9), fade * tone);
            }
        }
        // La caravana por la cresta del medio: una persona adelante y los camellos detrás.
        let k = ((h / 60.0).floor() as i32).max(1);
        let dark = Rgb(0.015, 0.012, 0.02);
        let step = ((self.bands.beat_phase * 2.0) as usize) % 2;
        let spacing = (16 * k) as f32 / w;
        for i in 0..=CAMELS {
            let fx = (self.walk - i as f32 * spacing).rem_euclid(1.1) - 0.05;
            let x = (fx * w).round();
            let crest = (self.dune(1, fx.clamp(0.0, 1.0), aspect) * h).round();
            if i == 0 {
                // La persona que guía: cabeza, túnica y un bastón.
                let px = x as i32 + 6 * k;
                let base = crest as i32;
                for dy in 0..7 * k {
                    let half = if dy > 4 * k { k } else { 0 };
                    for dx in -half..=half {
                        canvas.solid(px + dx, base - dy, dark);
                    }
                }
                canvas.solid(px, base - 8 * k, dark);
                for dy in 0..9 * k {
                    canvas.solid(px + 2 * k, base - dy, dark);
                }
                continue;
            }
            let rows = CAMEL.len() as i32 + 3;
            let top = crest as i32 - rows * k + k;
            let legs = LEGS[(step + i) % 2];
            for (r, line) in CAMEL.iter().chain(legs.iter()).enumerate() {
                for (c, ch) in line.bytes().enumerate() {
                    if ch != b'#' {
                        continue;
                    }
                    for dy in 0..k {
                        for dx in 0..k {
                            canvas.solid(x as i32 + c as i32 * k + dx, top + r as i32 * k + dy, dark);
                        }
                    }
                }
            }
        }
        // Una carpa con luz adentro, en la duna de adelante: el lado de la izquierda más
        // claro, la puerta encendida, y su luz sobre la arena en dos escalones.
        let tx = (w * 0.82).round();
        let base = (self.dune(2, 0.82, aspect) * h + 2.0).round();
        let tall = (h * 0.07).max(3.0).round();
        let warm = ((0.7 + 0.3 * self.bands.level.min(1.0)) * 4.0).round() / 4.0;
        let reach = (tall * 1.6) as i32;
        for dy in -reach / 2..reach / 2 {
            for dx in -reach..reach {
                let d = ((dx * dx) as f32 / (reach * reach) as f32 + (dy * dy * 4) as f32 / (reach * reach) as f32).sqrt();
                if d < 1.0 {
                    canvas.paint(tx as i32 + dx, base as i32 + dy, Rgb(1.0, 0.6, 0.3), if d < 0.55 { 0.12 } else { 0.06 } * warm);
                }
            }
        }
        for dy in 0..tall as i32 {
            let half = (dy as f32 / tall) * tall * 1.1;
            for dx in -(half as i32)..=half as i32 {
                let door = dx.abs() < (half * 0.25) as i32 && dy as f32 > tall * 0.45;
                let c = if door {
                    Rgb(1.0, 0.65, 0.3).scale(0.7 + 0.3 * warm)
                } else if dx < 0 {
                    Rgb(0.24, 0.16, 0.12)
                } else {
                    Rgb(0.15, 0.10, 0.08)
                };
                canvas.solid(tx as i32 + dx, (base - tall) as i32 + dy, c);
            }
        }
    }

    fn new_track(&mut self) {
        self.comets.clear();
        self.scenery.fade();
    }

    /// Un click lanza una estrella fugaz desde ahí.
    fn poke(&mut self, x: f32, y: f32) {
        self.launch(x, y.min(0.6));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(s: &mut Desert, bands: &Bands, seconds: f32) {
        for _ in 0..(seconds * 60.0) as usize {
            s.update(&Frame { dt: 1.0 / 60.0, bands, progress: Some(0.5), song_len: 180.0, playing: true }, 120, 34);
        }
    }

    #[test]
    fn noise_is_smooth_and_in_range() {
        for i in 0..200 {
            let x = i as f32 * 0.037;
            let (a, b) = (noise(x, 1.3, 9), noise(x + 0.01, 1.3, 9));
            assert!((0.0..=1.0).contains(&a));
            assert!((a - b).abs() < 0.05, "suave");
        }
    }

    #[test]
    fn the_caravan_walks_and_the_climax_brings_shooting_stars() {
        let mut s = Desert::new(1);
        let start = s.walk;
        run(&mut s, &Bands { climax: true, ..Bands::default() }, 1.0 / 60.0);
        assert_eq!(s.comets.len(), 3);
        assert!(s.glow > 0.9);
        run(&mut s, &Bands::default(), 5.0);
        assert!((s.walk - start).rem_euclid(1.0) > 0.02);
        assert!(s.comets.is_empty());
    }

    #[test]
    fn the_milky_way_is_brighter_in_its_band() {
        let s = Desert::new(2);
        let pal = Palette::default();
        // Sobre la banda (cerca de su centro) hay más luz que lejos de ella.
        let on = s.milky_way(2.0 * 0.5, 0.42, 2.0, &pal);
        let off = s.milky_way(0.05, 0.02, 2.0, &pal);
        assert!(on.0 + on.1 + on.2 > off.0 + off.1 + off.2);
    }

    #[test]
    fn draws_at_any_size() {
        let mut s = Desert::new(3);
        let bands = Bands { level: 1.0, intensity: 1.0, beat: true, climax: true, ..Bands::default() };
        run(&mut s, &bands, 1.0);
        s.poke(0.4, 0.2);
        for (w, h) in [(1, 1), (3, 2), (20, 5), (80, 24), (220, 60)] {
            let mut canvas = Canvas::new(w, h);
            s.draw(&mut canvas, &Palette::default());
        }
    }
}

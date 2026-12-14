//! Escena "ciudad": una ciudad se levanta durante la canción y sus ventanas siguen la música.
//!
//! El cielo y el clima son los del jardín ([`Scenery`]). Los edificios suben de a uno con
//! el avance; cada piso escucha una banda (graves abajo, agudos arriba), las balizas laten
//! con el pulso y los clímax lanzan fuegos artificiales.
//!
//! Dibujada como pixel art (método pixelcore): cielo en ocho franjas con el clima en modo
//! pixel; edificios con el canto que mira a la luz más claro, el otro más oscuro, el muro en
//! tres tramos, ventanas de 2 × 1 (atrás, de 1 × 2) que se encienden enteras, cornisa,
//! locales encendidos en la planta baja y estanques de agua en las azoteas planas. En la
//! vereda, faroles con su charco de luz; los fuegos artificiales son chispas de px con cola.

use std::f32::consts::TAU;

use crate::analysis::Bands;
use crate::canvas::Canvas;
use crate::color::Rgb;
use crate::palette::Palette;
use crate::plant::{Rng, smoothstep};
use crate::render::View;
use crate::scene::{Frame, Scene};
use crate::scenery::Scenery;

/// Alto de la calle, en píxeles.
const STREET: usize = 4;
/// Fracción de la canción que tarda un edificio en levantarse.
const RISE: f32 = 0.07;
/// El último edificio empieza a subir en este punto de la canción.
const BUILT_BY: f32 = 0.55;
const BURST_TIME: f32 = 1.7;

struct Building {
    /// Centro, ancho y alto final, como fracción del ancho y del alto del cielo.
    x: f32,
    width: f32,
    height: f32,
    /// Avance de la canción en que empieza a subir.
    birth: f32,
    /// Capa del fondo: más clara y sin detalle.
    back: bool,
    /// 0 plano, 1 antena, 2 escalonado, 3 aguja.
    roof: u8,
    seed: u32,
}

struct Burst {
    x: f32,
    y: f32,
    age: f32,
    size: f32,
    tint: u8,
    seed: u32,
}

struct Car {
    phase: f32,
    speed: f32,
}

pub struct City {
    pub scenery: Scenery,
    rng: Rng,
    time: f32,
    /// Reloj del tránsito: avanza con la música.
    traffic: f32,
    progress: f32,
    bands: Bands,
    beat_pulse: f32,
    climax_pulse: f32,
    hat_pulse: f32,
    buildings: Vec<Building>,
    bursts: Vec<Burst>,
    cars: Vec<Car>,
    /// Canción nueva: la ciudad se hunde y se arma otra.
    sinking: Option<f32>,
}

fn hash(a: u32, b: u32, c: u32) -> f32 {
    let mut h = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA6B) ^ c.wrapping_mul(0xC2B2_AE35);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    (h >> 8) as f32 / (1 << 24) as f32
}

impl City {
    pub fn new(seed: u64) -> Self {
        let mut scenery = Scenery::new(seed ^ 0xC17D_0001);
        scenery.bare = true;
        scenery.pixel = true;
        let mut city = City {
            scenery,
            rng: Rng::new(seed ^ 0x0B1D_5EED),
            time: 0.0,
            traffic: 0.0,
            progress: 0.0,
            bands: Bands::default(),
            beat_pulse: 0.0,
            climax_pulse: 0.0,
            hat_pulse: 0.0,
            buildings: Vec::new(),
            bursts: Vec::new(),
            cars: Vec::new(),
            sinking: None,
        };
        city.generate();
        city
    }

    fn generate(&mut self) {
        let rng = &mut self.rng;
        let mut buildings = Vec::new();
        // Fondo: bloques anchos y bajos que aparecen primero.
        let back = 9;
        for i in 0..back {
            buildings.push(Building {
                x: (i as f32 + 0.5 + rng.range(-0.3, 0.3)) / back as f32,
                width: rng.range(0.08, 0.13),
                height: rng.range(0.22, 0.48),
                birth: rng.range(0.0, 0.22),
                back: true,
                roof: 0,
                seed: (rng.next() * 1e6) as u32,
            });
        }
        // Frente: torres más angostas y altas, las del centro un poco más.
        let front = 8;
        for i in 0..front {
            let x = (i as f32 + 0.5 + rng.range(-0.35, 0.35)) / front as f32;
            let central = 1.0 - (x - 0.5).abs() * 1.2;
            buildings.push(Building {
                x,
                width: rng.range(0.05, 0.085),
                height: (rng.range(0.30, 0.70) * (0.65 + 0.5 * central)).min(0.86),
                birth: rng.range(0.04, BUILT_BY),
                back: false,
                roof: (rng.next() * 4.0) as u8 % 4,
                seed: (rng.next() * 1e6) as u32,
            });
        }
        // Las de atrás se dibujan primero; adelante, las más bajas tapan a las altas.
        buildings.sort_by(|a, b| b.back.cmp(&a.back).then(b.height.total_cmp(&a.height)));
        self.buildings = buildings;
        self.cars = (0..6).map(|_| Car { phase: rng.next(), speed: rng.range(0.05, 0.12) * if rng.next() < 0.5 { -1.0 } else { 1.0 } }).collect();
        self.bursts.clear();
    }

    fn presence(&self) -> f32 {
        self.sinking.map(|t| 1.0 - smoothstep(0.0, 1.0, t)).unwrap_or(1.0)
    }

    /// Cuánto ha subido un edificio, 0..1.
    fn risen(&self, b: &Building) -> f32 {
        let t = ((self.progress - b.birth) / RISE).clamp(0.0, 1.0);
        // Sube rápido y frena al llegar.
        (1.0 - (1.0 - t).powi(3)) * self.presence()
    }

    /// Fracción de la ciudad ya construida.
    #[cfg(test)]
    fn built(&self) -> f32 {
        self.buildings.iter().map(|b| self.risen(b)).sum::<f32>() / self.buildings.len().max(1) as f32
    }

    fn advance(&mut self, f: &Frame) {
        let (dt, b) = (f.dt, f.bands);
        self.time += dt;
        self.bands = *b;
        if f.playing {
            self.traffic += dt * (0.4 + 1.2 * b.level + (b.song.bpm / 240.0).min(1.0));
        }
        let decay = |v: f32, tau: f32, hit: bool| (v * (-dt / tau).exp()).max(if hit { 1.0 } else { 0.0 });
        self.beat_pulse = decay(self.beat_pulse, 0.28, b.beat);
        self.climax_pulse = decay(self.climax_pulse, 2.5, b.climax);
        self.hat_pulse = decay(self.hat_pulse, 0.15, b.hat);

        if let Some(t) = &mut self.sinking {
            *t += dt / 1.3;
            if *t >= 1.0 {
                self.sinking = None;
                self.progress = 0.0;
                self.generate();
            }
        } else if let Some(p) = f.progress {
            self.progress = p;
        } else if f.playing {
            self.progress = (self.progress + dt / f.song_len.max(1.0)).min(1.0);
        }

        // Fuegos artificiales: una tanda en cada clímax, uno suelto en cada cambio de sección.
        let count = if b.climax { 4 } else if b.section { 1 } else { 0 };
        for i in 0..count {
            self.bursts.push(Burst {
                x: self.rng.range(0.12, 0.88),
                y: self.rng.range(0.10, 0.42),
                age: -(i as f32) * self.rng.range(0.15, 0.35),
                size: self.rng.range(0.7, 1.2),
                tint: (self.rng.next() * 3.0) as u8,
                seed: (self.rng.next() * 1e6) as u32,
            });
        }
        for burst in &mut self.bursts {
            burst.age += dt;
        }
        self.bursts.retain(|b| b.age < BURST_TIME);

        self.scenery.update(dt, b, Some(self.progress), f.playing, 1.0, &[]);
    }

    fn draw_building(&self, canvas: &mut Canvas, b: &Building, ground: f32, pal: &Palette) {
        let risen = self.risen(b);
        if risen < 0.01 {
            return;
        }
        let atm = self.scenery.atmosphere();
        let bands = &self.bands;
        let w = canvas.w as f32;
        let half = ((b.width * w * 0.5).round() as i32).max(2);
        let full = (b.height * ground).round().max(3.0) as i32;
        let tall = (full as f32 * risen).round() as i32;
        let cx = (b.x * w).round() as i32;
        let day = atm.daylight;
        let haze = self.scenery.sky(1.0);
        let wall = Rgb(0.06, 0.07, 0.12).mix(Rgb(0.40, 0.44, 0.54), day * 0.85).mix(pal.stem, 0.10);
        let wall = if b.back { wall.mix(haze, 0.50) } else { wall };
        let night = 1.0 - 0.80 * day;
        let warm = Rgb(1.0, 0.82, 0.46);
        let lit_share = 0.16 + 0.42 * bands.intensity + 0.25 * self.climax_pulse;
        let tick = (self.time * 2.0) as u32;
        // Ventanas: adelante de 2 × 1 con pilares de un px; atrás, de 1 × 2 y más escasas.
        let (win_w, win_h, col_step, row_step) = if b.back { (1, 2, 2, 3) } else { (2, 1, 3, 2) };
        // Adelante, la planta baja es de locales (dos filas) y encima una cornisa.
        let base = if b.back { 1 } else { 3 };
        let shop = warm.mix(pal.accent, 0.35);
        for j in 0..tall {
            // `floor`: fila contada desde la calle; el edificio sube ya terminado.
            let floor = j;
            let v = floor as f32 / full as f32;
            let y = ground as i32 - 1 - j;
            let heard = if v < 0.34 { bands.bass } else if v < 0.67 { bands.mid } else { bands.treble };
            // El muro en tres tramos, más claro arriba (le da más el cielo).
            let tone = if v > 0.66 { 1.08 } else if v > 0.33 { 1.0 } else { 0.92 };
            for i in -half..=half {
                let mut color = if j == tall - 1 {
                    // Cornisa de la azotea.
                    wall.scale(1.3).mix(haze, 0.15)
                } else if i == -half && !b.back {
                    wall.scale(1.3)
                } else if i == half && !b.back {
                    wall.scale(0.72)
                } else {
                    wall.scale(tone)
                };
                let (ci, rj) = (i + half - 1, floor - base);
                if !b.back && floor < 2 && i.abs() < half {
                    // Locales: vitrinas encendidas y una puerta oscura al medio.
                    color = if i == 0 { Rgb(0.03, 0.03, 0.05) } else { color.mix(shop, (0.25 + 0.5 * night).min(0.8)) };
                } else if !b.back && floor == 2 {
                    color = wall.scale(1.18);
                } else if ci >= 0 && i < half && ci % col_step < win_w && rj >= 0 && rj % row_step < win_h && floor < full - 2 && j < tall - 1 {
                    // La ventana entera (sus 2 px) comparte estado.
                    let (col, row) = ((ci / col_step) as u32, (rj / row_step) as u32);
                    let mut lit = hash(b.seed, col, row) < lit_share * if b.back { 0.6 } else { 1.0 };
                    // Con los platillos, algunas ventanas cambian de estado.
                    if hash(b.seed ^ tick, col, row) < 0.03 + 0.10 * self.hat_pulse {
                        lit = !lit;
                    }
                    if lit {
                        let tint = if hash(b.seed, row, col) < 0.7 { warm.mix(pal.accent, 0.30) } else { pal.petal_light };
                        let glow = (0.30 + 0.70 * heard + 0.30 * self.beat_pulse) * if b.back { 0.55 } else { 1.0 };
                        // En tres escalones de luz.
                        color = color.mix(tint, ((glow * night).clamp(0.0, 1.0) * 3.0).round() / 3.0);
                    } else {
                        color = color.scale(0.65);
                    }
                }
                canvas.blend(cx + i, y, color, 1.0);
            }
        }
        if b.back || risen < 0.98 {
            return;
        }

        // Remate de la azotea.
        let top = ground as i32 - tall;
        let beacon = ((night * (0.25 + 0.75 * self.beat_pulse)) * 3.0).round() / 3.0;
        match b.roof {
            1 => {
                let mast = (full / 5).clamp(2, 7);
                for k in 1..=mast {
                    canvas.blend(cx, top - k, wall.scale(1.3), 1.0);
                }
                // Baliza: late con el pulso, en cruz cuando brilla.
                let red = Rgb(1.0, 0.18, 0.14);
                canvas.blend(cx, top - mast - 1, Rgb(0.25, 0.05, 0.05).mix(red, beacon), 1.0);
                if beacon > 0.5 {
                    for (dx, dy) in [(1, 0), (-1, 0), (0, -1)] {
                        canvas.glow(cx + dx, top - mast - 1 + dy, red, 0.35);
                    }
                }
            }
            2 => {
                // Dos escalones, cada uno con su cornisa.
                for (k, inset) in [(1, 1), (2, 1), (3, 1), (4, half / 2 + 1), (5, half / 2 + 1)] {
                    let span = (half - inset).max(1);
                    let last = k == 3 || k == 5;
                    for i in -span..=span {
                        canvas.blend(cx + i, top - k, if last { wall.scale(1.25) } else { wall.scale(0.92) }, 1.0);
                    }
                }
            }
            3 => {
                for k in 1..=half.min(6) {
                    for i in -(half - k)..=(half - k) {
                        canvas.blend(cx + i, top - k, if i == -(half - k) { wall.scale(1.25) } else { wall.scale(1.05) }, 1.0);
                    }
                }
                let tip = ((night * (0.3 + 0.7 * bands.treble)) * 3.0).round() / 3.0;
                canvas.blend(cx, top - half.min(6) - 1, wall.mix(pal.accent, tip), 1.0);
            }
            _ => {
                // Estanque de agua sobre patas, en las azoteas anchas.
                if half >= 3 {
                    let tx = cx + if b.seed.is_multiple_of(2) { -half + 2 } else { half - 4 };
                    let wood = Rgb(0.22, 0.14, 0.09).mix(wall, 0.4);
                    for (dx, dy) in [(0, 1), (2, 1)] {
                        canvas.blend(tx + dx, top - dy, wall.scale(0.8), 1.0);
                    }
                    for dy in 2..=3 {
                        for dx in 0..3 {
                            canvas.blend(tx + dx, top - dy, if dx == 0 { wood.scale(1.25) } else { wood }, 1.0);
                        }
                    }
                    canvas.blend(tx + 1, top - 4, wood.scale(0.8), 1.0);
                }
            }
        }
    }

    fn draw_street(&self, canvas: &mut Canvas, ground: f32, pal: &Palette) {
        let (w, h) = (canvas.w as i32, canvas.px_h() as i32);
        let atm = self.scenery.atmosphere();
        let k = self.presence();
        let night = 1.0 - 0.80 * atm.daylight;
        let asphalt = Rgb(0.04, 0.04, 0.06).mix(Rgb(0.20, 0.21, 0.24), atm.daylight * 0.8);
        // Mojada con la lluvia: refleja un poco el cielo y las ventanas.
        let wet = asphalt.mix(self.scenery.sky(1.0), 0.15 + 0.30 * atm.rain).add(pal.accent, 0.05 * atm.rain * self.bands.level);
        let curb = wet.scale(1.6).add(Rgb(0.05, 0.05, 0.06), 1.0);
        let held = (self.traffic * 8.0).floor() / 8.0;
        for y in ground as i32..h {
            for x in 0..w {
                let row = y - ground as i32;
                let dash = row == (STREET as i32) / 2 && (x + (held * 3.0) as i32).rem_euclid(8) < 3;
                let c = if row == 0 {
                    curb
                } else if dash {
                    wet.add(Rgb::WHITE, 0.10)
                } else {
                    wet
                };
                canvas.blend(x, y, c, 1.0);
            }
        }
        // Faroles en la vereda: poste de un px, la lámpara y su charco de luz en dos anillos.
        let lamp = Rgb(1.0, 0.86, 0.55);
        let pole = Rgb(0.10, 0.10, 0.13);
        let tall = ((ground * 0.12).round() as i32).clamp(3, 9);
        let gap = 24;
        let lit = (night * 3.0).round() / 3.0 * k;
        for n in 0..=w / gap {
            let x = n * gap + gap / 2;
            let base = ground as i32;
            for dy in 1..=tall {
                canvas.blend(x, base - dy, pole, k);
            }
            canvas.blend(x + 1, base - tall, pole, k);
            canvas.blend(x + 1, base - tall + 1, Rgb(0.25, 0.22, 0.18).mix(lamp, lit), k);
            if lit > 0.0 {
                for dx in -3..=4 {
                    let ring = if (dx as f32 - 0.5).abs() < 2.0 { 0.18 } else { 0.08 };
                    canvas.glow(x + dx, base, lamp, ring * lit);
                }
                for (dx, dy) in [(0, 0), (2, 0), (1, -1), (1, 1)] {
                    canvas.glow(x + dx, base - tall + 1 + dy, lamp, 0.20 * lit);
                }
            }
        }
        // Autos: carrocería de tres px, un faro blanco adelante con su haz en dos escalones y
        // una luz roja atrás.
        for (n, car) in self.cars.iter().enumerate() {
            let x = ((car.phase + held * car.speed).rem_euclid(1.0) * (w as f32 + 8.0)) as i32 - 4;
            let y = ground as i32 + if car.speed > 0.0 { 1 } else { (STREET as i32 - 1).max(1) };
            let dir = if car.speed > 0.0 { 1 } else { -1 };
            let body = [pal.petal, pal.accent, pal.leaf][n % 3].scale(0.55);
            for i in 0..3 {
                canvas.blend(x - dir * i, y, body, k);
            }
            canvas.blend(x + dir, y, Rgb(1.0, 0.96, 0.80), k);
            let beam = k * (1.0 - 0.7 * atm.daylight);
            canvas.glow(x + dir * 2, y, Rgb(1.0, 0.96, 0.80), 0.30 * beam);
            canvas.glow(x + dir * 3, y, Rgb(1.0, 0.96, 0.80), 0.12 * beam);
            canvas.blend(x - dir * 3, y, Rgb(0.95, 0.12, 0.10), k * 0.9);
        }
    }

    fn draw_bursts(&self, canvas: &mut Canvas, ground: f32, pal: &Palette) {
        let w = canvas.w as f32;
        for burst in self.bursts.iter().filter(|b| b.age >= 0.0) {
            let t = burst.age / BURST_TIME;
            let color = [pal.petal_light, pal.accent, pal.petal][burst.tint as usize % 3].mix(Rgb::WHITE, 0.25);
            let (cx, cy) = (burst.x * w, burst.y * ground);
            let reach = ground * 0.26 * burst.size;
            // Se apaga en tres escalones.
            let fade = ((1.0 - t).powf(1.3) * 3.0).ceil() / 3.0;
            // Destello al estallar: dos anillos.
            if t < 0.15 {
                for dy in -3i32..=3 {
                    for dx in -3i32..=3 {
                        let d = ((dx * dx + dy * dy) as f32).sqrt();
                        let k = if d < 1.5 { 0.5 } else if d < 3.2 { 0.2 } else { 0.0 };
                        canvas.glow(cx as i32 + dx, cy as i32 + dy, color, k);
                    }
                }
            }
            // Chispas de px: la cabeza clara y una cola de dos px que se oscurece; caen con
            // la gravedad.
            let rays = 18;
            for ray in 0..rays {
                let angle = ray as f32 / rays as f32 * TAU + hash(burst.seed, ray, 0) * 0.3;
                let power = 0.65 + 0.35 * hash(burst.seed, ray, 1);
                for (tail, tone) in [color.add(Rgb::WHITE, 0.35), color, color.scale(0.5)].into_iter().enumerate() {
                    let u = (t - tail as f32 * 0.03).max(0.0);
                    let r = reach * power * (1.0 - (-4.0 * u).exp());
                    let (x, y) = (cx + angle.cos() * r, cy + angle.sin() * r + reach * 0.55 * u * u);
                    if y < ground - 1.0 {
                        canvas.paint(x.round() as i32, y.round() as i32, tone, fade);
                    }
                }
            }
        }
    }
}

impl Scene for City {
    fn update(&mut self, frame: &Frame, _w: usize, _h: usize) {
        self.advance(frame);
    }

    fn draw(&self, canvas: &mut Canvas, pal: &Palette) {
        let ph = canvas.px_h();
        let ground = ph.saturating_sub(STREET).max(1) as f32;
        let view = View { cx: canvas.w as f32 / 2.0, ground, scale: ground.max(4.0), weight: 1.0 };
        let lift = 0.022 * self.bands.intensity + 0.09 * self.climax_pulse;
        let scenery = &self.scenery;
        canvas.clear(|x, y| {
            // Ocho franjas, con las costuras un poco corridas.
            let v = |y: f32| (y / ground).min(1.0);
            let seam = (1.4 * (x as f32 * 0.09 + (v(y as f32) * 8.0).floor() * 1.7).sin()).round();
            let band = ((v(y as f32 + seam) * 8.0).floor().clamp(0.0, 7.0) + 0.5) / 8.0;
            scenery.sky(band).mix(pal.bg_bottom, 0.12).add(pal.petal, lift)
        });

        self.scenery.draw_back(canvas, &view, pal);
        self.draw_bursts(canvas, ground, pal);
        for b in &self.buildings {
            self.draw_building(canvas, b, ground, pal);
        }
        self.draw_street(canvas, ground, pal);
        self.scenery.draw_front(canvas, &view, pal);
        // Todo a escalones fijos de color (los glifos y el Braille quedan aparte).
        for c in canvas.pixels_mut() {
            *c = c.posterize();
        }
    }

    /// Un click lanza un fuego artificial ahí.
    fn poke(&mut self, x: f32, y: f32) {
        if self.bursts.len() < 12 {
            self.bursts.push(Burst {
                x,
                y: y.min(0.7),
                age: 0.0,
                size: self.rng.range(0.8, 1.1),
                tint: (self.rng.next() * 3.0) as u8,
                seed: (self.rng.next() * 1e6) as u32,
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
    fn city_rises_with_the_song() {
        let mut city = City::new(1);
        let bands = Bands::default();
        city.update(&frame(&bands, 0.0), 120, 40);
        let start = city.built();
        city.update(&frame(&bands, 0.3), 120, 40);
        let middle = city.built();
        city.update(&frame(&bands, BUILT_BY + RISE), 120, 40);
        let end = city.built();
        assert!(start < 0.05, "empezó construida: {start}");
        assert!(start < middle && middle < end, "{start} {middle} {end}");
        assert!(end > 0.999, "no terminó: {end}");
    }

    #[test]
    fn climax_launches_fireworks() {
        let mut city = City::new(2);
        let bands = Bands { climax: true, ..Bands::default() };
        city.update(&frame(&bands, 0.5), 120, 40);
        assert_eq!(city.bursts.len(), 4);
        let quiet = Bands::default();
        for _ in 0..(60.0 * (BURST_TIME + 1.5)) as usize {
            city.update(&frame(&quiet, 0.5), 120, 40);
        }
        assert!(city.bursts.is_empty());
    }

    #[test]
    fn draws_at_any_size() {
        let mut city = City::new(3);
        let bands = Bands { bass: 0.7, treble: 0.6, level: 0.6, intensity: 0.8, climax: true, beat: true, hat: true, ..Bands::default() };
        for _ in 0..30 {
            city.update(&frame(&bands, 0.9), 80, 24);
        }
        for (w, h) in [(1, 1), (3, 2), (20, 5), (80, 24), (200, 60)] {
            let mut canvas = Canvas::new(w, h);
            city.draw(&mut canvas, &Palette::default());
        }
    }

    #[test]
    fn new_song_builds_another_city() {
        let mut city = City::new(4);
        let bands = Bands::default();
        city.update(&frame(&bands, 0.9), 120, 40);
        let before: Vec<f32> = city.buildings.iter().map(|b| b.height).collect();
        city.new_track();
        for _ in 0..100 {
            city.update(&frame(&bands, 0.0), 120, 40);
        }
        let after: Vec<f32> = city.buildings.iter().map(|b| b.height).collect();
        assert!(city.sinking.is_none() && city.built() < 0.05);
        assert_ne!(before, after);
    }
}

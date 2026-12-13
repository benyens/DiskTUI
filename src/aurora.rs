//! Escena "aurora boreal": cortinas de luz sobre un lago congelado, de noche.
//!
//! La aurora se enciende al empezar la canción y se apaga al final. Los medios la hacen
//! brillar, los agudos le dan el rizado fino, los graves la mecen y los clímax la abren en
//! una corona magenta. Si el ánimo trae lluvia, aquí nieva. Una cabaña con la ventana
//! encendida late con el pulso.
//!
//! Dibujada como pixel art (método pixelcore): cielo en franjas, estrellas de un px, la
//! aurora en rayos de 2 px con el borde de abajo encendido y la luz en escalones, cerros
//! nevados con la cara que mira a la aurora más clara, el lago que la refleja, y la orilla
//! con pinos nevados y una cabaña cuya ventana alumbra la nieve.

use std::f32::consts::TAU;

use crate::analysis::Bands;
use crate::canvas::Canvas;
use crate::color::Rgb;
use crate::palette::Palette;
use crate::plant::{Rng, smoothstep};
use crate::scene::{Frame, Scene};
use crate::scenery::Scenery;

/// Horizonte del lago, como fracción del alto.
const HORIZON: f32 = 0.66;
const MAX_FLAKES: usize = 400;
const MAX_STARS: usize = 3;

/// Nieve de noche, de la sombra a la luz.
const SNOW: [Rgb; 4] = [Rgb(0.08, 0.10, 0.17), Rgb(0.14, 0.18, 0.28), Rgb(0.23, 0.28, 0.40), Rgb(0.38, 0.45, 0.60)];

fn hash(a: u32, b: u32) -> f32 {
    let mut h = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA77).rotate_left(13);
    h ^= h >> 16;
    h = h.wrapping_mul(0x85EB_CA6B);
    h ^= h >> 13;
    h = h.wrapping_mul(0xC2B2_AE35);
    h ^= h >> 16;
    h as f32 / u32::MAX as f32
}

/// Intensidades que siguen a la música, en escalones de 1/24: un cambio chico no mueve
/// ningún px.
fn held(v: f32) -> f32 {
    (v * 24.0).round() / 24.0
}

/// Un pino con nieve: pisos que se abren hacia abajo; la primera fila de cada piso y su
/// borde izquierdo (donde se junta la nieve) en el tono claro de `ramp`, el cuerpo casi
/// negro, y un tronco de un px.
fn draw_snowy_pine(canvas: &mut Canvas, x: f32, foot: f32, tall: f32, tiers: f32, ramp: &dyn Fn(usize) -> Rgb) {
    let body = Rgb(0.02, 0.035, 0.05);
    let crown = (tall * 0.9).max(1.0);
    let rows_per_tier = (crown / tiers).max(1.0);
    let top = foot - tall;
    for j in 0..tall as i32 {
        let y = (top + j as f32) as i32;
        let v = j as f32 / crown;
        if v >= 1.0 {
            canvas.solid(x as i32, y, body);
            continue;
        }
        let within = (v * tiers).fract();
        let half = (tall * 0.28 * v * (0.55 + 0.45 * within)).round() as i32;
        let first_row = within < 1.0 / rows_per_tier;
        for dx in -half..=half {
            let snowy = j == 0 || first_row || (dx == -half && within < 0.75);
            canvas.solid(x as i32 + dx, y, if snowy { ramp(2) } else { body });
        }
    }
}

struct Flake {
    x: f32,
    y: f32,
    speed: f32,
    drift: f32,
}

/// Estrella fugaz (un click).
struct Shooting {
    x: f32,
    y: f32,
    age: f32,
}

pub struct Aurora {
    pub scenery: Scenery,
    rng: Rng,
    time: f32,
    /// Reloj de la aurora: corre más rápido con el tempo.
    flow: f32,
    progress: f32,
    bands: Bands,
    glow: f32,
    corona: f32,
    beat_pulse: f32,
    flakes: Vec<Flake>,
    shooting: Vec<Shooting>,
    fading: Option<f32>,
    /// Altura de cada cortina, para variar entre canciones.
    seed: f32,
}

impl Aurora {
    pub fn new(seed: u64) -> Self {
        let mut scenery = Scenery::new(seed ^ 0xA020_0001);
        scenery.bare = true;
        let mut rng = Rng::new(seed ^ 0x0A02_02A0);
        let seed = rng.range(0.0, 100.0);
        Aurora {
            scenery,
            rng,
            time: 0.0,
            flow: 0.0,
            progress: 0.0,
            bands: Bands::default(),
            glow: 0.0,
            corona: 0.0,
            beat_pulse: 0.0,
            flakes: Vec::new(),
            shooting: Vec::new(),
            fading: None,
            seed,
        }
    }

    fn presence(&self) -> f32 {
        self.fading.map(|t| 1.0 - smoothstep(0.0, 1.0, t)).unwrap_or(1.0)
    }

    /// Cuánto brilla la aurora: se enciende al empezar y se apaga al final.
    fn strength(&self) -> f32 {
        let on = smoothstep(0.0, 0.15, self.progress) * (1.0 - 0.7 * smoothstep(0.90, 1.0, self.progress));
        on * (0.35 + self.glow) * self.presence()
    }

    fn advance(&mut self, f: &Frame) {
        let (dt, b) = (f.dt, f.bands);
        self.time += dt;
        self.bands = *b;
        let tempo = if b.song.bpm > 0.0 { (b.song.bpm / 110.0).clamp(0.6, 1.6) } else { 1.0 };
        if f.playing {
            self.flow += dt * tempo * (0.6 + 0.8 * b.level);
        }
        self.glow += (0.25 + 0.75 * b.mid - self.glow) * (1.0 - (-dt / 0.6).exp());
        self.corona = (self.corona * (-dt / 2.5).exp()).max(if b.climax { 1.0 } else { 0.0 });
        self.beat_pulse = (self.beat_pulse * (-dt / 0.3).exp()).max(if b.beat { 1.0 } else { 0.0 });

        if let Some(t) = &mut self.fading {
            *t += dt / 1.5;
            if *t >= 1.0 {
                self.fading = None;
                self.progress = 0.0;
                self.seed = self.rng.range(0.0, 100.0);
            }
        } else if let Some(p) = f.progress {
            self.progress = p;
        } else if f.playing {
            self.progress = (self.progress + dt / f.song_len.max(1.0)).min(1.0);
        }

        // Nieve en vez de lluvia.
        let atm = self.scenery.atmosphere();
        let rate = (atm.rain * 60.0 + atm.clouds * 4.0) * dt;
        let count = rate as usize + usize::from(self.rng.next() < rate.fract());
        for _ in 0..count.min(MAX_FLAKES.saturating_sub(self.flakes.len())) {
            self.flakes.push(Flake { x: self.rng.next(), y: -0.02, speed: self.rng.range(0.03, 0.08), drift: self.rng.range(0.0, TAU) });
        }
        let wind = atm.wind;
        for fl in &mut self.flakes {
            fl.y += fl.speed * dt;
            fl.x += dt * (0.01 * (self.time * 1.3 + fl.drift).sin() + 0.04 * wind);
        }
        self.flakes.retain(|fl| fl.y < 1.0);
        for s in &mut self.shooting {
            s.age += dt;
        }
        self.shooting.retain(|s| s.age < 1.2);

        self.scenery.update(dt, b, Some(self.progress), f.playing, 1.0, &[]);
    }

    /// Colores de la aurora: verde clásico abajo, violeta arriba, tirados hacia la carátula
    /// y hacia el magenta en la corona.
    fn colors(&self, pal: &Palette) -> (Rgb, Rgb) {
        let low = Rgb(0.25, 1.0, 0.55).mix(pal.leaf, 0.25);
        let high = Rgb(0.55, 0.35, 1.0).mix(pal.petal, 0.30).mix(Rgb(1.0, 0.25, 0.75), 0.6 * self.corona);
        (low, high)
    }

    /// Reloj de la aurora a saltos de 1/8: las cortinas se mueven "de a dos", como en el
    /// pixel art, y no titilan de un cuadro al otro.
    fn stepped_flow(&self) -> f32 {
        (self.flow * 8.0).floor() / 8.0
    }

    /// Cielo de noche en franjas, estrellas de un px en tres brillos (unas pocas en cruz) y
    /// las cortinas de la aurora: rayos de 2 px, el borde de abajo encendido y la luz que se
    /// apaga hacia arriba en escalones. Al final, todo el cielo a escalones fijos de color.
    fn draw_sky(&self, canvas: &mut Canvas, hz: f32, pal: &Palette) {
        let (w, h) = (canvas.w, canvas.px_h() as f32);
        let atm = self.scenery.atmosphere();
        // Siempre de noche: con ánimos de día, apenas un azul más claro.
        let day = (atm.daylight * 4.0).round() / 4.0;
        let top = Rgb(0.01, 0.02, 0.06).mix(Rgb(0.04, 0.07, 0.16), day * 0.6);
        let low = Rgb(0.03, 0.06, 0.12).mix(Rgb(0.12, 0.16, 0.28), day * 0.6);
        let bands = 7.0;
        canvas.clear(|x, y| {
            let row = (y as f32 / hz * bands).floor();
            let seam = (1.4 * (x as f32 * 0.08 + row * 1.9).sin()).round();
            let band = ((y as f32 + seam) / hz * bands).floor().clamp(0.0, bands - 1.0);
            top.mix(low, band / (bands - 1.0)).mix(pal.bg_bottom, 0.05)
        });

        // Estrellas: la mayoría de un px; una de cada veinte, en cruz. Titilan a saltos.
        let visible = held(1.0 - 0.8 * atm.clouds);
        let blink = (self.time * 3.0) as u32;
        for i in 0..(w as u32 * 2) {
            let hash = i.wrapping_mul(2_654_435_761);
            let (x, y) = (((hash % 997) as f32 / 997.0 * w as f32) as i32, (((hash >> 12) % 991) as f32 / 991.0 * hz * 0.9) as i32);
            let level = (hash >> 20) % 3;
            if level == 0 {
                continue;
            }
            let dim = blink.wrapping_add(i * 7).is_multiple_of(11);
            let k = visible * if dim { 0.12 } else { 0.18 * level as f32 };
            canvas.glow(x, y, Rgb::WHITE, k);
            if hash % 20 == 0 && !dim {
                for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                    canvas.glow(x + dx, y + dy, Rgb::WHITE, k * 0.45);
                }
            }
        }

        let power = self.strength();
        if power > 0.01 {
            let (low_c, high_c) = self.colors(pal);
            let b = &self.bands;
            let (t, sd) = (self.stepped_flow(), self.seed);
            let (bass, treble, corona) = (held(b.bass), held(b.treble), held(self.corona));
            let power = held(power);
            for x in 0..w {
                let u = x as f32 / w as f32;
                // Los rayos van de a dos columnas: grupos, no puntos sueltos.
                let ur = (x / 2 * 2) as f32 / w as f32;
                let sway = (0.03 + 0.05 * bass) * (u * 2.0 + t * 0.4).sin();
                let ripple = 0.012 * treble * (u * 60.0 + t * 6.0).sin();
                for (k, (base, depth, weight)) in [(0.34f32, 0.42f32, 1.0f32), (0.22, 0.30, 0.55), (0.46, 0.26, 0.40)].into_iter().enumerate() {
                    let k = k as f32;
                    // Pliegues: el borde de abajo sube y baja como una cinta.
                    let edge = base + sway + ripple + 0.09 * (u * (2.2 + 0.7 * k) + t * (0.25 + 0.1 * k) + sd + k * 2.0).sin()
                        + 0.035 * (u * 7.0 - t * 0.6 + k).sin();
                    let rays = 0.55 + 0.45 * ((ur * (70.0 + 20.0 * k) + (ur * 7.0 + t).sin() * 4.0).sin()).powi(2);
                    let rays = (rays * 4.0).round() / 4.0;
                    let flare = 1.0 + 1.2 * corona * (u * 5.0 + t * 2.0 + k).sin().max(0.0);
                    let edge_px = (edge * hz * 1.3).round();
                    let top_px = ((edge - depth * (0.6 + 0.4 * rays)) * hz * 1.3).round();
                    for y in top_px.max(0.0) as i32..(edge_px as i32).min(hz as i32) {
                        // Cuatro escalones de abajo hacia arriba; los dos px del borde, más.
                        let v = ((y as f32 - top_px) / (edge_px - top_px).max(1.0)).clamp(0.0, 1.0);
                        let step = (v * 4.0).floor().min(3.0) / 3.0;
                        let rim = y as f32 >= edge_px - 2.0;
                        let fall = if rim { 1.25 } else { step.powf(2.2) };
                        let color = high_c.mix(low_c, step.powf(0.6));
                        let light = power * weight * rays * flare * fall * 0.55;
                        canvas.glow(x as i32, y, if rim { low_c.mix(Rgb::WHITE, 0.2) } else { color }, (light / 0.04).floor() * 0.04);
                    }
                }
            }
        }

        // Estrellas fugaces: una cabeza blanca y una cola de px en tres tonos.
        for s in &self.shooting {
            let t = s.age / 1.2;
            for k in (0..10).rev() {
                let back = k as f32 * 0.012;
                let (x, y) = (((s.x + t * 0.25 - back) * w as f32).round() as i32, ((s.y + t * 0.10 - back * 0.4) * h).round() as i32);
                if (y as f32) < hz {
                    let tone = [1.0, 0.7, 0.45, 0.25][(k as usize * 4 / 10).min(3)];
                    canvas.glow(x, y, Rgb::WHITE, ((1.0 - t) * tone * 3.0).ceil() / 3.0);
                }
            }
        }

        let sky_rows = (hz as usize).min(canvas.px_h()) * canvas.w;
        for c in &mut canvas.pixels_mut()[..sky_rows] {
            *c = c.posterize();
        }
    }

    /// Montañas del otro lado del lago: unas pocas cumbres de laderas rectas; la cara que
    /// mira a la izquierda (de donde viene la luz) un tono más clara, la nieve de arriba con
    /// el borde serruchado, y al pie un borde de bosque chico.
    fn draw_mountains(&self, canvas: &mut Canvas, hz: f32, glow: Rgb) {
        let (w, h) = (canvas.w, canvas.px_h() as f32);
        let lit = held(self.strength().min(1.0));
        let shade = Rgb(0.07, 0.09, 0.15);
        let face = Rgb(0.12, 0.15, 0.24).mix(glow, 0.10 * lit);
        let cap = Rgb(0.26, 0.31, 0.44).mix(glow, 0.15 * lit);
        let cap_shade = Rgb(0.17, 0.21, 0.31).mix(glow, 0.08 * lit);
        let sd = self.seed as u32;
        let peaks: Vec<(f32, f32)> = (0..6)
            .map(|i| ((i as f32 + 0.2 + 0.6 * hash(sd, i)) / 6.0 * w as f32, h * (0.08 + 0.13 * hash(sd, i + 10))))
            .collect();
        let height = |x: f32| peaks.iter().map(|&(px, ph)| ph - (x - px).abs() * 0.9).fold(h * 0.03, f32::max);
        for x in 0..w {
            let xf = x as f32;
            let peak = height(xf).round();
            let top = (hz - peak) as i32;
            let west = height(xf + 1.0) < height(xf - 1.0);
            // La nieve baja hasta un tercio de la cumbre, con el borde de a 2 px.
            let snowline = top + ((peak * 0.35) + 2.0 * hash(x as u32 / 2, sd + 3)).round() as i32;
            for y in top.max(0)..hz as i32 {
                let c = match (y < snowline && peak > h * 0.06, west) {
                    (true, true) => cap,
                    (true, false) => cap_shade,
                    (false, true) => face,
                    (false, false) => shade,
                };
                canvas.solid(x as i32, y, c);
            }
            let k = hash(x as u32 / 2, 31);
            if k > 0.4 {
                for y in (hz as i32 - 1 - (k * 2.0) as i32)..hz as i32 {
                    canvas.solid(x as i32, y, Rgb(0.02, 0.035, 0.06));
                }
            }
        }
    }

    /// El lago congelado: refleja el cielo (estirado y apagado), con vetas de hielo de un px
    /// y un borde claro donde el hielo toca la orilla de enfrente.
    fn draw_lake(&self, canvas: &mut Canvas, hz: f32) {
        let (w, h) = (canvas.w, canvas.px_h());
        let ice = Rgb(0.06, 0.09, 0.15);
        for y in hz as usize..h {
            let depth = y as f32 - hz;
            let streak = hash(y as u32, 7);
            let (from, len) = ((hash(y as u32, 8) * w as f32) as i32, (w as f32 * (0.1 + 0.3 * hash(y as u32, 9))) as i32);
            for x in 0..w {
                let src = canvas.pixel(x as i32, (hz - 1.0 - depth * 1.6).max(0.0) as i32).unwrap_or(Rgb::BLACK);
                let mut c = ice.mix(src, 0.30);
                if depth < 1.0 {
                    c = c.add(Rgb::WHITE, 0.10);
                } else if streak < 0.22 && (x as i32 - from).rem_euclid(w as i32) < len {
                    c = c.add(Rgb::WHITE, 0.05);
                }
                canvas.solid(x as i32, y as i32, c.posterize());
            }
        }
    }

    /// La orilla de este lado: nieve en tres tonos (teñida por la aurora), pinos con nieve en
    /// las ramas, y la cabaña con su ventana encendida, que alumbra la nieve en escalones y
    /// echa humo por la chimenea.
    fn draw_shore(&self, canvas: &mut Canvas, hz: f32, pal: &Palette, glow: Rgb) {
        let (w, h) = (canvas.w as f32, canvas.px_h() as f32);
        let lit = held(self.strength().min(1.0));
        let snow = |i: usize| SNOW[i.min(3)].mix(glow, 0.10 * lit);
        let shore = (hz + (h - hz) * 0.55).round();
        let span = w * 0.45;
        let ground = |x: f32| (shore - (1.0 - (x / span).clamp(0.0, 1.0)).powf(0.5) * (h - hz) * 0.25).round();

        // Ventana: su luz cae sobre la nieve en escalones.
        let cx = (w * 0.22).round();
        let base = ground(cx);
        let window = Rgb(1.0, 0.72, 0.38).mix(pal.accent, 0.2);
        let warm = held(self.presence() * (0.7 + 0.3 * self.beat_pulse));
        let pool = |x: f32, y: f32| {
            let d = ((x - cx - 2.0) / (h * 0.22)).hypot((y - base) / (h * 0.08));
            ((1.0 - d).max(0.0) * warm * 2.6).floor().min(2.0) as usize
        };

        for x in 0..(span as i32 + 1) {
            let top = ground(x as f32) as i32;
            for y in top..h as i32 {
                let from_top = y - top;
                let steps = pool(x as f32, y as f32);
                // Ondas del viento en la nieve: una fila más oscura cada cuatro.
                let drift = (y + (1.5 * (x as f32 * 0.19).sin()).round() as i32).rem_euclid(4) == 0;
                let i = if from_top == 0 { 3 } else if from_top < 3 { 2 } else { 1 - usize::from(drift) };
                canvas.solid(x, y, snow(i + steps).add(window, 0.06 * steps as f32));
            }
        }
        // Pinos con nieve: el borde de cada piso, blanco; el cuerpo, casi negro.
        for (i, u) in [0.03f32, 0.09, 0.14, 0.31, 0.38].into_iter().enumerate() {
            let x = (u * w).round();
            let tall = (h * (0.16 + 0.04 * (i % 3) as f32)).max(4.0).round();
            let foot = ground(x);
            draw_snowy_pine(canvas, x, foot, tall, 3.0 + (i % 2) as f32, &snow);
        }
        // La cabaña: techo nevado, troncos en dos tonos, puerta y ventana.
        let wall_w = (h * 0.075).round().max(3.0);
        let wall_h = (h * 0.06).round().max(2.0);
        let roof_h = (wall_w * 0.6).round().max(2.0);
        let logs = [Rgb(0.10, 0.06, 0.05), Rgb(0.16, 0.10, 0.07)];
        for j in 0..wall_h as i32 {
            for dx in -(wall_w as i32)..=wall_w as i32 {
                let steps = pool(cx + dx as f32, base - j as f32);
                canvas.solid(cx as i32 + dx, base as i32 - 1 - j, logs[(j % 2) as usize].add(window, 0.05 * steps as f32));
            }
        }
        let roof_base = base - 1.0 - wall_h;
        for j in 0..roof_h as i32 {
            let half = wall_w + 1.0 - j as f32 * (wall_w + 1.0) / roof_h;
            for dx in -(half.round() as i32)..=half.round() as i32 {
                let edge = j == 0;
                canvas.solid(cx as i32 + dx, roof_base as i32 - j, if edge { snow(1) } else { snow(3 - usize::from(j == 1)) });
            }
        }
        // Chimenea y humo: bocanadas que suben a saltos.
        let chimney = (cx + wall_w * 0.5).round() as i32;
        for j in 0..2 {
            canvas.solid(chimney, roof_base as i32 - roof_h as i32 + 1 - j, logs[0]);
        }
        let puff_t = (self.time * 8.0).floor() / 8.0;
        for p in 0..4 {
            let age = (puff_t * 0.35 + p as f32 * 0.25).fract();
            let (px, py) = (chimney as f32 + 1.0 + age * 4.0, roof_base - roof_h - 1.0 - age * h * 0.12);
            let r = 0.5 + age * 1.5;
            for dy in -(r as i32)..=r as i32 {
                for dx in -(r as i32)..=r as i32 {
                    if (dx * dx + dy * dy) as f32 <= r * r + 0.5 {
                        canvas.blend(px as i32 + dx, py as i32 + dy, Rgb(0.42, 0.45, 0.55), ((1.0 - age) * 3.0).ceil() / 3.0 * 0.35);
                    }
                }
            }
        }
        // Puerta y ventana (con su cruz).
        for j in 0..(wall_h as i32 - 1).max(1) {
            canvas.solid(cx as i32 - wall_w as i32 + 2, base as i32 - 1 - j, Rgb(0.05, 0.03, 0.03));
        }
        let (wx, wy) = (cx as i32 + (wall_w * 0.4) as i32, base as i32 - 1 - (wall_h as i32 + 1) / 2);
        for (dx, dy) in [(0, 0), (1, 0), (0, -1), (1, -1)] {
            canvas.solid(wx + dx, wy + dy, window.scale(0.55 + 0.45 * warm));
        }
        for ring in 1..=2 {
            for dy in -2 - ring..=1 + ring {
                for dx in -1 - ring * 2..=2 + ring * 2 {
                    canvas.glow(wx + dx, wy + dy, window, 0.04 * warm);
                }
            }
        }

        // Adelante a la derecha, un banco de nieve con dos pinos en sombra que enmarcan.
        let bank = |x: f32| (h - (h - hz) * 0.32 * (1.0 - ((w - x) / (w * 0.24)).clamp(0.0, 1.0).powi(2)).sqrt()).round();
        for x in (w * 0.76) as i32..w as i32 {
            let top = bank(x as f32) as i32;
            for y in top..h as i32 {
                canvas.solid(x, y, snow(if y == top { 2 } else { 0 }));
            }
        }
        let dark = |i: usize| SNOW[0].scale(0.35 + 0.25 * i.min(2) as f32);
        for (u, tall) in [(0.90f32, 0.52f32), (0.975, 0.68)] {
            let x = (u * w).round();
            draw_snowy_pine(canvas, x, bank(x), (tall * h).round(), 5.0, &dark);
        }
    }
}

impl Scene for Aurora {
    fn update(&mut self, frame: &Frame, _w: usize, _h: usize) {
        self.advance(frame);
    }

    fn draw(&self, canvas: &mut Canvas, pal: &Palette) {
        let (w, h) = (canvas.w as f32, canvas.px_h() as f32);
        if w < 1.0 || h < 2.0 {
            return;
        }
        let hz = (h * HORIZON).floor().max(1.0);
        let (glow, _) = self.colors(pal);
        self.draw_sky(canvas, hz, pal);
        self.draw_mountains(canvas, hz, glow);
        self.draw_lake(canvas, hz);
        self.draw_shore(canvas, hz, pal, glow);
        // Nieve: copos de un px; los de cerca (los más rápidos) más claros.
        let flake = Rgb(0.92, 0.95, 1.0);
        for fl in &self.flakes {
            let (x, y) = ((fl.x * w).round() as i32, (fl.y * h).round() as i32);
            canvas.blend(x, y, flake, if fl.speed > 0.06 { 0.85 } else { 0.45 });
        }
    }

    fn new_track(&mut self) {
        if self.fading.is_none() {
            self.fading = Some(0.0);
        }
        self.scenery.fade();
    }

    fn poke(&mut self, x: f32, y: f32) {
        if self.shooting.len() < MAX_STARS {
            self.shooting.push(Shooting { x, y: y.min(HORIZON - 0.1), age: 0.0 });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(bands: &Bands, progress: f32) -> Frame<'_> {
        Frame { dt: 1.0 / 60.0, bands, progress: Some(progress), song_len: 120.0, playing: true }
    }

    fn run(a: &mut Aurora, bands: &Bands, progress: f32, seconds: f32) {
        for _ in 0..(seconds * 60.0) as usize {
            a.update(&frame(bands, progress), 120, 40);
        }
    }

    #[test]
    fn lights_up_with_the_song_and_the_mids() {
        let mut a = Aurora::new(1);
        run(&mut a, &Bands::default(), 0.0, 1.0);
        assert!(a.strength() < 0.02, "encendida antes de tiempo");
        run(&mut a, &Bands::default(), 0.5, 3.0);
        let calm = a.strength();
        run(&mut a, &Bands { mid: 1.0, ..Bands::default() }, 0.5, 3.0);
        assert!(a.strength() > calm * 1.8, "los medios no la avivan: {calm} → {}", a.strength());
        run(&mut a, &Bands::default(), 1.0, 3.0);
        assert!(a.strength() < calm, "no se apagó al final");
    }

    #[test]
    fn rain_becomes_snow_and_stays_bounded() {
        let mut a = Aurora::new(2);
        a.scenery.force_mood(Some(crate::mood::Mood::Sad));
        run(&mut a, &Bands::default(), 0.5, 20.0);
        assert!(!a.flakes.is_empty() && a.flakes.len() <= MAX_FLAKES);
        for _ in 0..10 {
            a.poke(0.5, 0.2);
        }
        assert_eq!(a.shooting.len(), MAX_STARS);
    }

    #[test]
    fn draws_at_any_size() {
        let mut a = Aurora::new(3);
        let bands = Bands { mid: 1.0, treble: 1.0, bass: 1.0, climax: true, beat: true, ..Bands::default() };
        run(&mut a, &bands, 0.5, 1.0);
        a.poke(0.3, 0.2);
        for (w, h) in [(1, 1), (3, 2), (20, 5), (80, 24), (200, 60)] {
            let mut canvas = Canvas::new(w, h);
            a.draw(&mut canvas, &Palette::default());
        }
    }
}

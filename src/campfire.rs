//! Escena "fogata": un claro del bosque de noche, con una fogata que arde al ritmo de la
//! canción.
//!
//! El fuego se enciende al empezar, crece con los graves y la intensidad, y queda en
//! brasas al final. Los agudos sueltan chispas y los clímax levantan una llamarada; el humo
//! sube y se lo lleva el viento.
//!
//! Hecha con el método de pixelcore: planos de profundidad (cielo, dos cordones de cerros con
//! neblina, el borde del bosque, el claro, los pinos de adelante que enmarcan), cada material
//! con su rampa de colores, y una sola luz con causa, el fuego, que sube escalones ENTEROS de
//! la rampa en lo que tiene cerca: el pasto en un pozo de luz, la cara de la carpa que lo
//! mira, el borde de los pinos, las piedras, el humo de abajo. Sin degradés sueltos ni
//! puntitos: todo en grupos de px y en pocos tonos. El cielo, la luna, la aurora y el clima
//! son los del jardín ([`Scenery`]).

use crate::analysis::Bands;
use crate::canvas::Canvas;
use crate::color::Rgb;
use crate::palette::Palette;
use crate::plant::{Rng, smoothstep};
use crate::render::View;
use crate::scene::{Frame, Scene};
use crate::scenery::Scenery;

/// Cuadrícula de calor de las llamas; la fila 0 es la de arriba.
const FIRE_W: usize = 40;
const FIRE_H: usize = 44;
/// Enfriamiento máximo por fila: fija la altura de la llama para un mismo combustible.
const COOLING: f32 = 0.055;
/// Paso fijo de la simulación del fuego.
const FIRE_STEP: f32 = 1.0 / 30.0;
const MAX_SPARKS: usize = 300;
/// Desde qué calor se ve la llama, y dónde empieza cada uno de sus cinco tonos.
const FLAME_MIN: f32 = 0.20;
const FLAME_STEPS: [f32; 5] = [FLAME_MIN, 0.32, 0.48, 0.66, 0.85];
const MAX_PUFFS: usize = 40;
/// Escalones de luz que el fuego sube en lo que ilumina.
const LIGHT_STEPS: f32 = 3.0;

const fn hex(c: u32) -> Rgb {
    Rgb(((c >> 16) & 0xff) as f32 / 255.0, ((c >> 8) & 0xff) as f32 / 255.0, (c & 0xff) as f32 / 255.0)
}

/// Rampas de oscuro a claro, de noche y de día: la sombra tira a azul, la luz a cálido.
const PINE_NIGHT: [Rgb; 6] = [hex(0x070d10), hex(0x0c171a), hex(0x122523), hex(0x1b372c), hex(0x2a4f35), hex(0x416b3d)];
const PINE_DAY: [Rgb; 6] = [hex(0x10241e), hex(0x173a2a), hex(0x225232), hex(0x306a38), hex(0x45843e), hex(0x64a04a)];
const GRASS_NIGHT: [Rgb; 6] = [hex(0x0a100d), hex(0x111c15), hex(0x1a2a1b), hex(0x273d22), hex(0x3a542a), hex(0x587234)];
const GRASS_DAY: [Rgb; 6] = [hex(0x24381e), hex(0x30502a), hex(0x3e6630), hex(0x4e7c36), hex(0x66963e), hex(0x84b04a)];
const DIRT: [Rgb; 6] = [hex(0x120c0a), hex(0x201510), hex(0x332216), hex(0x4c321e), hex(0x6a4828), hex(0x8e6636)];
const STONE: [Rgb; 5] = [hex(0x121318), hex(0x22232a), hex(0x363740), hex(0x52535c), hex(0x76757c)];
const BARK: [Rgb; 5] = [hex(0x120a08), hex(0x22140d), hex(0x381f12), hex(0x55301a), hex(0x7a4a26)];
const SMOKE: [Rgb; 4] = [hex(0x1c1c24), hex(0x2c2c36), hex(0x42424e), hex(0x5c5c68)];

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
    let a = hash(i as i32 as u32, seed);
    let b = hash((i as i32 + 1) as u32, seed);
    a + (b - a) * f
}

/// Escalones de color para el cielo: 14 por canal.
fn posterize(c: Rgb) -> Rgb {
    let q = |v: f32| (v.clamp(0.0, 1.0) * 14.0).round() / 14.0;
    Rgb(q(c.0), q(c.1), q(c.2))
}

/// Un tono de una rampa, de noche o de día (el día en cuartos: sin cambios que se noten cuadro a cuadro).
fn tone(night: &[Rgb], day: &[Rgb], i: usize, daylight: f32) -> Rgb {
    let i = i.min(night.len() - 1);
    night[i].mix(day[i.min(day.len() - 1)], daylight)
}

struct Spark {
    /// Posición relativa a la base del fuego, en fracciones del alto del cielo.
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    age: f32,
    life: f32,
    wobble: f32,
}

/// Una bocanada de humo: sube, crece y se aclara. Posición en fracciones del lienzo, desde
/// la base del fuego.
struct Puff {
    x: f32,
    y: f32,
    vx: f32,
    age: f32,
    life: f32,
}

/// Un pino, como receta: cada uno con su alto, ancho, pisos e inclinación.
struct Pine {
    /// Centro, como fracción del ancho.
    x: f32,
    /// Alto, como fracción del alto del lienzo.
    height: f32,
    /// Medio ancho de la base, como fracción del alto.
    width: f32,
    tiers: f32,
    /// Corrimiento de la punta, en fracciones del medio ancho.
    lean: f32,
    seed: u32,
}

/// Dónde va cada cosa en un lienzo de `w` × `ph` px.
struct Layout {
    /// El borde del claro: donde se paran los árboles del fondo.
    horizon: f32,
    fire_x: f32,
    /// La base del fuego.
    fire_y: f32,
}

fn layout(w: f32, ph: f32) -> Layout {
    Layout { horizon: (ph * 0.68).round(), fire_x: (w * 0.5).round(), fire_y: (ph * 0.88).round() }
}

/// La luz del fuego, para lo que la recibe: sube escalones enteros de la rampa de cada
/// material, más cerca más escalones.
#[derive(Clone, Copy)]
struct Firelight {
    x: f32,
    y: f32,
    /// Cuánto alumbra: 0 apagado, ~1 fuego alto.
    level: f32,
    /// Alcance, en px.
    reach: f32,
    warm: Rgb,
}

impl Firelight {
    /// Escalones de luz en (x, y). `squash` estira la distancia vertical: el suelo se ve en
    /// perspectiva, así que su pozo de luz es más ancho que alto.
    fn steps(&self, x: f32, y: f32, squash: f32) -> usize {
        let d = (x - self.x).hypot((y - self.y) * squash) / self.reach.max(1.0);
        ((1.0 - d).max(0.0) * self.level * (LIGHT_STEPS + 0.4)).floor().min(LIGHT_STEPS) as usize
    }

    /// La misma luz, con más alcance (para lo alto, que la recibe de más lejos).
    fn wider(&self, k: f32) -> Firelight {
        Firelight { reach: self.reach * k, ..*self }
    }

    /// Un tono ya subido `steps` escalones, con un toque del color del fuego.
    fn tint(&self, c: Rgb, steps: usize) -> Rgb {
        c.add(self.warm, 0.05 * steps as f32)
    }
}

/// Línea de px enteros, sin suavizado: cuerdas y palos.
fn px_line(canvas: &mut Canvas, (x0, y0): (f32, f32), (x1, y1): (f32, f32), c: Rgb) {
    let steps = (x1 - x0).abs().max((y1 - y0).abs()).ceil().max(1.0) as i32;
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        canvas.blend((x0 + (x1 - x0) * t).round() as i32, (y0 + (y1 - y0) * t).round() as i32, c, 1.0);
    }
}

impl Pine {
    /// Un pino en pisos: cada piso, un triángulo de ramas que se abre hacia abajo, un poco
    /// distinto a cada lado. La mitad que mira a la luna (o al sol) va un escalón más clara,
    /// el borde de abajo de cada piso uno más oscuro, y lo que mira al fuego sube los
    /// escalones de su luz; el borde de ese lado, uno más.
    fn draw(&self, canvas: &mut Canvas, base: f32, step: usize, sky_left: bool, fire: &Firelight, ramp: &dyn Fn(usize) -> Rgb) {
        let (w, ph) = (canvas.w as f32, canvas.px_h() as f32);
        let cx = self.x * w;
        let tall = (self.height * ph).max(4.0);
        let half = (self.width * ph).max(1.5);
        let top = base - tall;
        let crown = tall - (tall * 0.10).max(1.0);
        for y in top.floor() as i32..base.ceil() as i32 {
            let v = (y as f32 - top) / crown.max(1.0);
            if v >= 1.0 {
                let r = (half * 0.10).max(0.5);
                for x in (cx - r).round() as i32..=(cx + r).round() as i32 {
                    canvas.blend(x, y, ramp(step.saturating_sub(1)), 1.0);
                }
                continue;
            }
            let tier = v.max(0.0) * self.tiers;
            let (index, within) = (tier.floor() as u32, tier.fract());
            let mid = cx + self.lean * half * (1.0 - v);
            let spread = half * (0.08 + 0.92 * v) * (0.45 + 0.55 * within);
            let left = spread * (0.85 + 0.3 * hash(self.seed, index * 2));
            let right = spread * (0.85 + 0.3 * hash(self.seed, index * 2 + 1));
            let (x0, x1) = ((mid - left).round() as i32, (mid + right).round() as i32);
            for x in x0..=x1 {
                let xf = x as f32;
                let west = xf < mid;
                let toward = west == (fire.x < mid);
                let steps = if toward { fire.steps(xf, y as f32, 0.6) } else { 0 };
                let rim = toward && steps > 0 && (x == x0 || x == x1);
                let i = step + usize::from(west == sky_left) + steps + usize::from(rim);
                let i = i.saturating_sub(usize::from(within > 0.78 && !rim));
                canvas.blend(x, y, fire.tint(ramp(i), steps), 1.0);
            }
        }
    }
}

pub struct Campfire {
    pub scenery: Scenery,
    rng: Rng,
    time: f32,
    progress: f32,
    bands: Bands,
    beat_pulse: f32,
    climax_pulse: f32,
    kick_pulse: f32,
    heat: Vec<f32>,
    step_clock: f32,
    sparks: Vec<Spark>,
    puffs: Vec<Puff>,
    puff_clock: f32,
    /// El borde del bosque, al fondo del claro: la fila de atrás y la de adelante.
    far: Vec<Pine>,
    edge: Vec<Pine>,
    /// Los pinos grandes de adelante, que enmarcan.
    near: Vec<Pine>,
    /// Canción nueva: el fuego se apaga y se vuelve a encender.
    dying: Option<f32>,
}

impl Campfire {
    pub fn new(seed: u64) -> Self {
        let mut scenery = Scenery::new(seed ^ 0xF06A_7A01);
        scenery.bare = true;
        scenery.pixel = true;
        let mut fire = Campfire {
            scenery,
            rng: Rng::new(seed ^ 0x00B0_5C0E),
            time: 0.0,
            progress: 0.0,
            bands: Bands::default(),
            beat_pulse: 0.0,
            climax_pulse: 0.0,
            kick_pulse: 0.0,
            heat: vec![0.0; FIRE_W * FIRE_H],
            step_clock: 0.0,
            sparks: Vec::new(),
            puffs: Vec::new(),
            puff_clock: 0.0,
            far: Vec::new(),
            edge: Vec::new(),
            near: Vec::new(),
            dying: None,
        };
        fire.plant_trees();
        fire
    }

    /// El bosque: al fondo del claro, una fila apretada de pinos chicos y otra adelante en
    /// grupos con huecos; en las orillas, pinos grandes. El centro queda libre para el fuego
    /// y la carpa.
    fn plant_trees(&mut self) {
        let rng = &mut self.rng;
        let mut pine = |x: f32, height: (f32, f32), width: (f32, f32), tiers: (f32, f32), lean: f32| Pine {
            x,
            height: rng.range(height.0, height.1),
            width: rng.range(width.0, width.1),
            tiers: rng.range(tiers.0, tiers.1).floor(),
            lean: rng.range(-lean, lean),
            seed: (rng.next() * 1e6) as u32,
        };
        let mut far = Vec::new();
        let mut x = -0.02;
        while x < 1.02 {
            far.push(pine(x, (0.04, 0.09), (0.025, 0.04), (2.0, 4.0), 0.1));
            x += 0.012 + 0.013 * hash(far.len() as u32, 77);
        }
        let mut edge = Vec::new();
        let mut x = -0.02;
        let mut n = 0u32;
        while x < 1.02 {
            // Un grupo de dos a cinco pinos, y después un claro.
            for _ in 0..2 + (hash(n, 91) * 4.0) as u32 {
                edge.push(pine(x, (0.06, 0.19), (0.03, 0.06), (3.0, 6.0), 0.15));
                x += 0.018 + 0.014 * hash(edge.len() as u32, 92);
            }
            x += 0.05 * hash(n, 93);
            n += 1;
        }
        let near = [(0.035, 0.92), (0.12, 0.74), (0.885, 0.8), (0.975, 0.96)]
            .into_iter()
            .map(|(x, h)| {
                let mut p = pine(x, (0.12, 0.15), (0.12, 0.15), (5.0, 7.0), 0.08);
                p.x += (hash(p.seed, 1) - 0.5) * 0.02;
                p.height = h * (0.92 + 0.08 * hash(p.seed, 2));
                p
            })
            .collect();
        // Los más altos atrás: se dibujan primero.
        edge.sort_by(|a, b| b.height.total_cmp(&a.height));
        self.far = far;
        self.edge = edge;
        self.near = near;
    }

    fn presence(&self) -> f32 {
        self.dying.map(|t| 1.0 - smoothstep(0.0, 1.0, t)).unwrap_or(1.0)
    }

    /// Cuánto arde el fuego: 0 apagado, ~1 fuego alto, hasta 1.35 en una llamarada.
    fn fuel(&self) -> f32 {
        let b = &self.bands;
        let kindle = smoothstep(0.0, 0.10, self.progress);
        let embers = 1.0 - 0.75 * smoothstep(0.93, 1.0, self.progress);
        let music = 0.36 + 0.45 * b.bass + 0.25 * b.intensity + 0.35 * self.climax_pulse + 0.12 * self.kick_pulse;
        (self.presence() * embers * (0.12 + kindle * music)).min(1.35)
    }

    /// Calor total de las llamas, para las pruebas.
    #[cfg(test)]
    fn blaze(&self) -> f32 {
        self.heat.iter().sum()
    }

    fn step_fire(&mut self) {
        let fuel = self.fuel();
        let lean = (self.scenery.atmosphere().wind * 1.5).clamp(-1.0, 1.0);
        for y in 0..FIRE_H - 1 {
            for x in 0..FIRE_W {
                // Cada celda toma el calor de una vecina de abajo y pierde un poco.
                let drift = (self.rng.next() * 3.0) as i32 - 1 + if self.rng.next() < lean.abs() { -lean.signum() as i32 } else { 0 };
                let from = (x as i32 + drift).clamp(0, FIRE_W as i32 - 1) as usize;
                let below = self.heat[(y + 1) * FIRE_W + from];
                self.heat[y * FIRE_W + x] = (below - self.rng.next() * COOLING).max(0.0);
            }
        }
        // La base: más ancha y caliente cuanto más combustible.
        let reach = 0.28 + 0.34 * fuel.min(1.0);
        for x in 0..FIRE_W {
            let d = ((x as f32 + 0.5) / FIRE_W as f32 - 0.5).abs() * 2.0;
            let heat = if d < reach { fuel * (1.0 - 0.85 * (d / reach).powi(2)) * self.rng.range(0.75, 1.0) } else { 0.0 };
            self.heat[(FIRE_H - 1) * FIRE_W + x] = heat;
        }
    }

    fn spawn_sparks(&mut self, count: usize, fuel: f32) {
        let wind = self.scenery.atmosphere().wind;
        for _ in 0..count.min(MAX_SPARKS.saturating_sub(self.sparks.len())) {
            let spark = Spark {
                x: self.rng.range(-0.06, 0.06),
                y: -self.rng.range(0.04, 0.22) * fuel.max(0.3),
                vx: self.rng.range(-0.07, 0.07) + 0.25 * wind,
                vy: -self.rng.range(0.22, 0.55),
                age: 0.0,
                life: self.rng.range(1.1, 2.6),
                wobble: self.rng.range(0.0, std::f32::consts::TAU),
            };
            self.sparks.push(spark);
        }
    }

    fn advance(&mut self, f: &Frame) {
        let (dt, b) = (f.dt, f.bands);
        self.time += dt;
        self.bands = *b;
        let decay = |v: f32, tau: f32, hit: bool| (v * (-dt / tau).exp()).max(if hit { 1.0 } else { 0.0 });
        self.beat_pulse = decay(self.beat_pulse, 0.30, b.beat);
        self.climax_pulse = decay(self.climax_pulse, 2.2, b.climax);
        self.kick_pulse = decay(self.kick_pulse, 0.20, b.kick);

        if let Some(t) = &mut self.dying {
            *t += dt / 1.3;
            if *t >= 1.0 {
                self.dying = None;
                self.progress = 0.0;
                self.sparks.clear();
                self.puffs.clear();
                self.plant_trees();
            }
        } else if let Some(p) = f.progress {
            self.progress = p;
        } else if f.playing {
            self.progress = (self.progress + dt / f.song_len.max(1.0)).min(1.0);
        }

        self.step_clock += dt;
        while self.step_clock >= FIRE_STEP {
            self.step_clock -= FIRE_STEP;
            self.step_fire();
        }

        // Chispas: un goteo con los agudos y ráfagas con cada golpe.
        let fuel = self.fuel();
        let trickle = fuel * (3.0 + 28.0 * b.treble) * dt;
        let mut count = trickle as usize + usize::from(self.rng.next() < trickle.fract());
        count += if b.climax { 45 } else { 0 } + if b.section { 12 } else { 0 };
        count += if b.hat { 3 } else { 0 } + if b.kick { 2 } else { 0 };
        if fuel > 0.15 {
            self.spawn_sparks(count, fuel);
        }
        for s in &mut self.sparks {
            s.age += dt;
            s.x += (s.vx + 0.05 * (self.time * 3.0 + s.wobble).sin()) * dt;
            s.y += s.vy * dt;
            s.vy *= 1.0 - 0.35 * dt;
        }
        self.sparks.retain(|s| s.age < s.life);

        // Humo: una bocanada cada tanto mientras hay fuego; sube y el viento la corre.
        let wind = self.scenery.atmosphere().wind;
        self.puff_clock += dt * (0.5 + fuel);
        if self.puff_clock > 0.35 {
            self.puff_clock = 0.0;
            if fuel > 0.1 && self.puffs.len() < MAX_PUFFS {
                let puff = Puff { x: self.rng.range(-0.01, 0.01), y: -0.05 - 0.25 * fuel.min(1.0), vx: 0.012 + 0.05 * wind + self.rng.range(-0.006, 0.006), age: 0.0, life: self.rng.range(3.5, 5.5) };
                self.puffs.push(puff);
            }
        }
        for p in &mut self.puffs {
            p.age += dt;
            p.y -= 0.09 * dt;
            p.x += p.vx * dt;
        }
        self.puffs.retain(|p| p.age < p.life);

        self.scenery.update(dt, b, Some(self.progress), f.playing, 1.0, &[]);
    }

    /// Color de la llama según su calor, teñido con la carátula.
    fn flame(heat: f32, pal: &Palette) -> Rgb {
        let deep = pal.petal.scale(0.35);
        let body = pal.petal.mix(Rgb(1.0, 0.35, 0.08), 0.55);
        let bright = pal.accent.mix(Rgb(1.0, 0.75, 0.20), 0.60);
        let core = Rgb(1.0, 0.96, 0.80);
        if heat < 0.25 {
            deep.mix(body, heat / 0.25)
        } else if heat < 0.55 {
            body.mix(bright, (heat - 0.25) / 0.30)
        } else {
            bright.mix(core, ((heat - 0.55) / 0.45).min(1.0))
        }
    }

    /// La llama en cinco tonos fijos: el calor elige el escalón, nunca un color intermedio.
    /// Lo más frío (bajo `FLAME_MIN`) no se dibuja: la cola de la llama se corta neta.
    fn flame_step(heat: f32, pal: &Palette) -> Rgb {
        let step = FLAME_STEPS.iter().filter(|&&t| heat >= t).count().max(1) - 1;
        Self::flame(0.12 + step as f32 * 0.22, pal)
    }

    /// La luz del fuego: cuánto arde, latiendo con el pulso, en cuartos (no parpadea por
    /// cambios chicos), y casi nada de día.
    fn light(&self) -> f32 {
        let atm = self.scenery.atmosphere();
        let raw = self.fuel().min(1.2) * (0.8 + 0.2 * self.beat_pulse) * (1.0 - 0.7 * atm.daylight);
        (raw * 4.0).round() / 4.0
    }

    /// Calor de las llamas en la celda (gx, gy), promediado con sus vecinas de la derecha y
    /// de abajo: bordes en grupos y no en px sueltos.
    fn heat_at(&self, gx: usize, gy: usize) -> f32 {
        let (x0, y0) = (gx.min(FIRE_W - 1), gy.min(FIRE_H - 1));
        let (x1, y1) = ((x0 + 1).min(FIRE_W - 1), (y0 + 1).min(FIRE_H - 1));
        let h = |x: usize, y: usize| self.heat[y * FIRE_W + x];
        (h(x0, y0) + h(x1, y0) + h(x0, y1) + h(x1, y1)) * 0.25
    }

    /// Nubes chatas en el cielo, del tono de la franja de abajo: una fila larga y otra más
    /// corta encima. Rompen las franjas lisas y se corren con el viento de a px entero.
    fn draw_streaks(&self, canvas: &mut Canvas, horizon: f32, bands: f32, tint: Rgb) {
        let w = canvas.w as f32;
        let drift = self.time * (1.2 + 4.0 * self.scenery.atmosphere().wind);
        for b in 0..(bands as u32 - 2) {
            let k = hash(b * 7 + 1, 4242);
            if k < 0.4 {
                continue;
            }
            let len = (w * (0.06 + 0.12 * hash(b, 31))).round().max(6.0);
            let span = w + len;
            let x0 = ((hash(b + 11, 2) * span + drift * (0.6 + k)) % span - len).round() as i32;
            let y = ((b as f32 + 0.4 + 0.3 * hash(3, b + 5)) / bands * horizon).round() as i32;
            let c = self.scenery.sky((b as f32 + 1.5) / bands).mix(tint, 0.12);
            let inset = (len * (0.15 + 0.15 * k)).round() as i32;
            for x in x0..x0 + len as i32 {
                canvas.blend(x, y, c, 1.0);
                if x >= x0 + inset && x < x0 + len as i32 - inset / 2 {
                    canvas.blend(x, y - 1, c, 1.0);
                }
            }
        }
    }

    /// Dos cordones de cerros con neblina: el lejano más claro y chato, el cercano más
    /// oscuro y con pinos chicos en la cresta. Cada uno es una silueta de un tono; en las
    /// laderas que miran a la luna (o al sol), la cresta se enciende un px.
    fn draw_ridges(&self, canvas: &mut Canvas, horizon: f32, sky_left: bool) {
        let ph = canvas.px_h() as f32;
        let sky_low = self.scenery.sky(0.95);
        let ridges = [
            (0.20, 0.10, 0.014, 11u32, hex(0x1e2540), hex(0x3a4668), 0.50, false),
            (0.11, 0.06, 0.024, 23u32, hex(0x101724), hex(0x26324a), 0.70, true),
        ];
        for (base, amp, freq, seed, body, rim, haze, crest) in ridges {
            let (body, rim) = (sky_low.mix(body, haze), sky_low.mix(rim, haze));
            let top = |x: f32| horizon - ph * (base + amp * noise(x * freq, seed) + amp * 0.35 * noise(x * freq * 3.7, seed + 1));
            for x in 0..canvas.w as i32 {
                let xf = x as f32;
                // Sube hacia la derecha: la ladera mira a la izquierda.
                let lit = (top(xf + 1.5) < top(xf - 1.5)) == sky_left;
                // Pinos en la cresta: dientes de 3 px, cada uno de su alto, con huecos.
                let tooth = if crest {
                    let k = hash(x.div_euclid(3) as u32, seed);
                    let tip = 1 - (x.rem_euclid(3) - 1).abs();
                    if k < 0.3 { 0 } else { (1 + (k * 3.0) as i32) * (1 + tip) / 2 }
                } else {
                    0
                };
                let t = top(xf).round() as i32 - tooth;
                for y in t.max(0)..horizon as i32 {
                    canvas.blend(x, y, if lit && y == t { rim } else { body }, 1.0);
                }
            }
        }
    }

    /// El claro: pasto de dos tonos según la distancia, matas en trazos cortos, la tierra
    /// pisada alrededor del fuego, y el pozo de luz en escalones.
    fn draw_clearing(&self, canvas: &mut Canvas, lay: &Layout, fire: &Firelight, day: f32) {
        let grass = |i: usize| tone(&GRASS_NIGHT, &GRASS_DAY, i, day);
        let (w, ph) = (canvas.w as i32, canvas.px_h() as i32);
        let top = lay.horizon as i32;
        let (rx, ry) = (w as f32 * 0.11, (ph as f32 - lay.horizon) * 0.30);
        let far = |x: i32, y: i32| usize::from(((y - top) as f32) < (ph - top) as f32 * 0.35 + (2.0 * noise(x as f32 * 0.06, 5)).round());
        let dirt = |x: i32, y: i32| {
            let (dx, dy) = ((x as f32 - fire.x) / rx, (y as f32 - fire.y) / ry);
            dx * dx + dy * dy < 1.0 - 0.22 * hash((x / 2) as u32, (y / 2) as u32 + 50)
        };
        for y in top..ph {
            for x in 0..w {
                let steps = fire.steps(x as f32, y as f32, 2.4);
                let c = if dirt(x, y) { DIRT[(2 + steps).min(5)] } else { grass(1 + far(x, y) + steps) };
                canvas.blend(x, y, fire.tint(c, steps), 1.0);
            }
        }
        // Matas: trazos de 2 px (3 de cerca), un tono más claros que el pasto.
        let cell = 4;
        for gy in top / cell..ph / cell + 1 {
            for gx in 0..w / cell + 1 {
                let k = hash(gx as u32 + 300, gy as u32);
                let x = gx * cell + (hash(gx as u32, gy as u32 + 7) * cell as f32) as i32;
                let y = gy * cell + (hash(gx as u32 + 9, gy as u32) * cell as f32) as i32;
                if k > 0.45 || y < top + 2 || y >= ph || dirt(x, y) {
                    continue;
                }
                let steps = fire.steps(x as f32, y as f32, 2.4);
                let base = 1 + far(x, y) + steps;
                let tall = if far(x, y) == 1 { 2 } else { 3 };
                for i in 0..tall {
                    canvas.blend(x, y - i, fire.tint(grass(base + 1), steps), 1.0);
                }
            }
        }
    }

    /// La carpa, al lado del fuego: la mitad que mira al fuego toma su luz, la otra queda en
    /// sombra. La puerta abierta deja ver el farol de adentro; los vientos van a estacas.
    fn draw_tent(&self, canvas: &mut Canvas, lay: &Layout, fire: &Firelight, pal: &Palette, day: f32) {
        let (w, ph) = (canvas.w as f32, canvas.px_h() as f32);
        if w < 60.0 {
            return;
        }
        let cloth = |k: f32| pal.petal.mix(hex(0x6a3a2a), 0.35).scale(k);
        let (tx, base) = ((w * 0.27).round(), lay.fire_y - 1.0);
        let (half, tall) = ((w * 0.075).max(4.0).round(), (ph * 0.17).max(4.0).round());
        let apex = base - tall;
        let rope = hex(0x2a2220).add(fire.warm, 0.04 * fire.level);
        px_line(canvas, (tx, apex), (tx - half - 5.0, base + 1.0), rope);
        px_line(canvas, (tx, apex), (tx + half + 5.0, base + 1.0), rope);
        let lantern = hex(0xffb45a).scale(0.55 + 0.12 * self.beat_pulse.round());
        for y in apex as i32..=base as i32 {
            let v = (y as f32 - apex) / tall;
            let reach = (half * v).round() as i32;
            let door = (reach as f32 * 0.4) as i32;
            for i in -reach..=reach {
                let x = tx as i32 + i;
                let steps = if i > 0 { fire.steps(x as f32, y as f32, 0.8) } else { 0 };
                let c = if v > 0.45 && i.abs() <= door {
                    if day < 0.5 { lantern } else { cloth(0.16) }
                } else if i == 0 {
                    cloth(0.62 + 0.10 * steps as f32)
                } else if i > 0 {
                    cloth(0.42 + 0.14 * steps as f32)
                } else {
                    cloth(0.26)
                };
                canvas.blend(x, y, c, 1.0);
            }
        }
    }

    /// Un tronco para sentarse, al otro lado del fuego: la corteza de arriba recibe la luz;
    /// el corte muestra sus anillos.
    fn draw_bench(&self, canvas: &mut Canvas, lay: &Layout, fire: &Firelight) {
        let w = canvas.w as f32;
        if w < 50.0 {
            return;
        }
        let (x0, x1, y) = ((lay.fire_x + w * 0.10).round() as i32, (lay.fire_x + w * 0.20).round() as i32, lay.fire_y as i32);
        for x in x0..=x1 {
            let steps = fire.steps(x as f32, y as f32, 1.0);
            for (row, base) in [(0, 2usize), (1, 1), (2, 0)] {
                let grain = usize::from(hash(x as u32, row as u32 + 9) > 0.72 && row == 1);
                let i = if row == 0 { base + steps } else { base + steps / 2 };
                canvas.blend(x, y - 2 + row, fire.tint(BARK[(i + grain).min(4)], steps), 1.0);
            }
        }
        for (row, i) in [(0, 4), (1, 3), (2, 2)] {
            canvas.blend(x1 + 1, y - 2 + row, BARK[i], 1.0);
        }
    }

    /// El fuego: piedras en anillo, leños cruzados con brasas, y las llamas en cinco tonos.
    fn draw_fire(&self, canvas: &mut Canvas, lay: &Layout, fire: &Firelight, pal: &Palette) {
        let ph = canvas.px_h() as f32;
        let (fx, fy) = (lay.fire_x, lay.fire_y);
        let (fw, fh) = ((ph * 0.22).max(6.0), (ph * 0.40).max(6.0));
        let ring = (fw * 0.55).max(3.0);
        let lit = fire.steps(fx, fy, 1.0).min(2);
        for k in 0..11 {
            let a = k as f32 / 11.0 * std::f32::consts::TAU + 0.3;
            let (sx, sy) = ((fx + a.cos() * ring).round() as i32, (fy + a.sin() * ring * 0.3).round() as i32);
            for (ox, oy, i) in [(-1, 0, 2usize), (0, 0, 2), (1, 0, 1), (-1, 1, 1), (0, 1, 0), (1, 1, 0)] {
                canvas.blend(sx + ox, sy + oy, STONE[(i + lit).min(4)], 1.0);
            }
        }
        let span = (fw * 0.35).max(3.0) as i32;
        let glow = (self.time * 3.0) as u32;
        for k in -span..=span {
            let rise = (k.abs() as f32 * 0.22) as i32;
            let ember = fire.level > 0.0 && hash(k as u32, glow) > 0.75;
            let log = if ember { Self::flame(0.3, pal) } else { BARK[1] };
            canvas.blend(fx as i32 + k, fy as i32 - rise, log, 1.0);
            canvas.blend(fx as i32 + k, fy as i32 - (span as f32 * 0.22) as i32 + rise, BARK[2], 1.0);
        }
        for j in 0..fh as i32 {
            for i in 0..fw as i32 {
                let (gx, gy) = ((i as f32 / fw * FIRE_W as f32) as usize, (j as f32 / fh * FIRE_H as f32) as usize);
                let heat = self.heat_at(gx, gy);
                if heat >= FLAME_MIN {
                    canvas.blend((fx - fw / 2.0) as i32 + i, (fy - 1.0 - fh) as i32 + j, Self::flame_step(heat, pal), 1.0);
                }
            }
        }
    }

    /// El humo: bocanadas que suben y crecen; las de abajo, encendidas por el fuego. Cada
    /// una es un disco en px enteros, en tres opacidades.
    fn draw_smoke(&self, canvas: &mut Canvas, lay: &Layout, fire: &Firelight) {
        let (w, ph) = (canvas.w as f32, canvas.px_h() as f32);
        for p in &self.puffs {
            let k = p.age / p.life;
            let (x, y) = ((lay.fire_x + p.x * w).round() as i32, (lay.fire_y + p.y * ph).round() as i32);
            let r = (ph * (0.015 + 0.05 * k)).round().max(1.0);
            let alpha = ((1.0 - k) * 3.0).ceil() / 3.0 * 0.22;
            let lit = fire.level > 0.0 && lay.fire_y - (y as f32) < ph * 0.42;
            let c = if lit { SMOKE[3].mix(fire.warm, 0.4) } else { SMOKE[(1.0 + 2.0 * (1.0 - k)).round() as usize] };
            let ri = r as i32;
            for dy in -ri..=ri {
                for dx in -ri..=ri {
                    if ((dx * dx + dy * dy) as f32) <= r * r + r * 0.8 {
                        canvas.blend(x + dx, y + dy, c, alpha);
                    }
                }
            }
        }
    }
}

impl Scene for Campfire {
    fn update(&mut self, frame: &Frame, _w: usize, _h: usize) {
        self.advance(frame);
    }

    fn draw(&self, canvas: &mut Canvas, pal: &Palette) {
        let ph = canvas.px_h() as f32;
        let w = canvas.w as f32;
        if w < 2.0 || ph < 4.0 {
            return;
        }
        let lay = layout(w, ph);
        let horizon = lay.horizon;
        let view = View { cx: w / 2.0, ground: horizon, scale: horizon.max(4.0), weight: 1.0 };
        let atm = self.scenery.atmosphere();
        let day = (atm.daylight * 4.0).round() / 4.0;
        let level = self.light();
        let fire = Firelight { x: lay.fire_x, y: lay.fire_y, level, reach: w * (0.16 + 0.14 * level.min(1.0)), warm: Self::flame(0.6, pal) };
        // De qué lado viene la luz del cielo: la luna de noche, el sol de día.
        let [sun, moon] = self.scenery.lights(canvas, &view);
        let sky_left = if atm.daylight > 0.5 { sun.0 } else { moon.0 } < w / 2.0;

        // El cielo en franjas, con las costuras un poco corridas.
        let (scenery, tint, bands) = (&self.scenery, pal.bg_bottom, 8.0);
        canvas.clear(|x, y| {
            let y = y as f32;
            if y >= horizon {
                return GRASS_NIGHT[1];
            }
            let row = (y / horizon * bands).floor();
            let seam = (1.4 * (x as f32 * 0.09 + row * 1.7).sin()).round();
            let band = ((y + seam) / horizon * bands).floor().clamp(0.0, bands - 1.0);
            scenery.sky((band + 0.5) / bands).mix(tint, 0.12)
        });
        self.draw_streaks(canvas, horizon, bands, tint);
        self.scenery.draw_back(canvas, &view, pal);
        // El sol, la luna, la aurora y las nubes vienen suaves: en el cielo, a escalones.
        let sky_rows = (horizon as usize).min(canvas.px_h()) * canvas.w;
        for c in &mut canvas.pixels_mut()[..sky_rows] {
            *c = posterize(*c);
        }
        self.draw_ridges(canvas, horizon, sky_left);
        self.draw_clearing(canvas, &lay, &fire, day);

        // El borde del bosque, al fondo del claro: dos filas de pinos, la de atrás con más
        // neblina.
        let sky_low = self.scenery.sky(0.95);
        let mist = |i: usize| tone(&PINE_NIGHT, &PINE_DAY, i, day).mix(sky_low, 0.45);
        let haze = |i: usize| tone(&PINE_NIGHT, &PINE_DAY, i, day).mix(sky_low, 0.26);
        let back = fire.wider(1.3);
        for pine in &self.far {
            pine.draw(canvas, horizon, 1, sky_left, &back, &mist);
        }
        for pine in &self.edge {
            pine.draw(canvas, horizon + 2.0, 1, sky_left, &back, &haze);
        }

        self.draw_tent(canvas, &lay, &fire, pal, day);
        self.draw_bench(canvas, &lay, &fire);
        self.draw_fire(canvas, &lay, &fire, pal);
        self.draw_smoke(canvas, &lay, &fire);

        // Los pinos grandes de adelante: casi negros, con el borde que mira al fuego encendido.
        let dark = |i: usize| tone(&PINE_NIGHT, &PINE_DAY, i, day * 0.8);
        let front = fire.wider(1.6);
        for pine in &self.near {
            pine.draw(canvas, ph, 0, sky_left, &front, &dark);
        }

        // Chispas: un px cada una, en tres tonos según les queda vida.
        for s in &self.sparks {
            let step = ((1.0 - s.age / s.life) * 3.0).ceil().clamp(1.0, 3.0);
            let (x, y) = ((lay.fire_x + s.x * ph * 2.0).round() as i32, (lay.fire_y + s.y * ph).round() as i32);
            canvas.blend(x, y, Self::flame(0.12 + 0.26 * (step - 1.0), pal), self.presence());
        }
        self.scenery.draw_front(canvas, &view, pal);
    }

    /// Un click aviva el fuego: una nube de chispas.
    fn poke(&mut self, _x: f32, _y: f32) {
        let fuel = self.fuel().max(0.4);
        self.spawn_sparks(35, fuel);
        self.kick_pulse = 1.0;
    }

    fn new_track(&mut self) {
        if self.dying.is_none() {
            self.dying = Some(0.0);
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

    fn burn(fire: &mut Campfire, bands: &Bands, progress: f32, seconds: f32) -> f32 {
        for _ in 0..(seconds * 60.0) as usize {
            fire.update(&frame(bands, progress), 120, 40);
        }
        fire.blaze()
    }

    #[test]
    fn fire_kindles_grows_with_bass_and_ends_in_embers() {
        let mut fire = Campfire::new(1);
        let quiet = Bands::default();
        let loud = Bands { bass: 0.9, intensity: 0.8, level: 0.8, ..Bands::default() };
        let spark = burn(&mut fire, &quiet, 0.0, 3.0);
        let calm = burn(&mut fire, &quiet, 0.3, 3.0);
        let high = burn(&mut fire, &loud, 0.3, 3.0);
        let embers = burn(&mut fire, &quiet, 1.0, 3.0);
        assert!(spark < calm, "no prendió: {spark} vs {calm}");
        assert!(high > calm * 1.5, "los graves no avivan: {calm} vs {high}");
        assert!(embers < calm * 0.6, "no quedó en brasas: {embers} vs {calm}");
    }

    #[test]
    fn climax_throws_sparks() {
        let mut fire = Campfire::new(2);
        let quiet = Bands::default();
        burn(&mut fire, &quiet, 0.4, 1.0);
        let before = fire.sparks.len();
        let climax = Bands { climax: true, ..Bands::default() };
        fire.update(&frame(&climax, 0.4), 120, 40);
        assert!(fire.sparks.len() >= before + 40, "{} → {}", before, fire.sparks.len());
        burn(&mut fire, &Bands { treble: 1.0, hat: true, ..Bands::default() }, 0.4, 20.0);
        assert!(fire.sparks.len() <= MAX_SPARKS);
        assert!(fire.puffs.len() <= MAX_PUFFS && !fire.puffs.is_empty(), "humo: {}", fire.puffs.len());
    }

    #[test]
    fn draws_at_any_size() {
        let mut fire = Campfire::new(3);
        let bands = Bands { bass: 0.8, treble: 0.7, level: 0.7, intensity: 0.8, climax: true, beat: true, hat: true, ..Bands::default() };
        burn(&mut fire, &bands, 0.5, 1.0);
        for (w, h) in [(1, 1), (3, 2), (20, 5), (80, 24), (200, 60)] {
            let mut canvas = Canvas::new(w, h);
            fire.draw(&mut canvas, &Palette::default());
        }
    }

    #[test]
    fn new_song_puts_the_fire_out_and_lights_it_again() {
        let mut fire = Campfire::new(4);
        let bands = Bands { bass: 0.6, ..Bands::default() };
        let lit = burn(&mut fire, &bands, 0.5, 3.0);
        fire.new_track();
        burn(&mut fire, &bands, 0.5, 1.2);
        assert!(fire.fuel() < 0.05, "sigue ardiendo: {}", fire.fuel());
        let again = burn(&mut fire, &bands, 0.5, 4.0);
        assert!(fire.dying.is_none());
        assert!(again > lit * 0.6, "no volvió a prender: {lit} vs {again}");
    }

    #[test]
    fn the_fire_lights_what_is_near_in_whole_steps() {
        // De noche, con fuego: el pasto junto al fuego está más claro que el de la orilla, y
        // la carpa del lado del fuego más clara que la del otro lado.
        let mut fire = Campfire::new(5);
        let bands = Bands { bass: 0.8, intensity: 0.7, ..Bands::default() };
        burn(&mut fire, &bands, 0.5, 2.0);
        let (w, h) = (160, 45);
        let mut canvas = Canvas::new(w, h);
        fire.draw(&mut canvas, &Palette::default());
        let lay = layout(w as f32, canvas.px_h() as f32);
        let luma = |c: Rgb| 0.3 * c.0 + 0.6 * c.1 + 0.1 * c.2;
        let near = canvas.pixel((lay.fire_x - 14.0) as i32, lay.fire_y as i32 + 2).unwrap();
        let far = canvas.pixel(30, canvas.px_h() as i32 - 3).unwrap();
        assert!(luma(near) > luma(far) + 0.02, "{near:?} vs {far:?}");
        // Pocos tonos: el claro entero (sin la llama) cabe en unas decenas de colores.
        let mut tones = std::collections::HashSet::new();
        for y in (lay.horizon as i32 + 1)..canvas.px_h() as i32 {
            for x in 40..(w as i32 - 40) {
                let (r, g, b) = canvas.pixel(x, y).unwrap().to_u8();
                tones.insert((r, g, b));
            }
        }
        assert!(tones.len() < 140, "{} tonos en el claro", tones.len());
    }

    #[test]
    fn trees_and_tent_stand_on_the_ground() {
        // En varios tamaños: la carpa toca el suelo y los pinos de adelante llegan abajo.
        for (w, h) in [(120, 32), (97, 29), (200, 50), (81, 23)] {
            let mut fire = Campfire::new(7);
            let quiet = Bands::default();
            fire.update(&frame(&quiet, 0.5), w, h);
            let mut canvas = Canvas::new(w, h);
            fire.draw(&mut canvas, &Palette::default());
            let ph = canvas.px_h();
            let lay = layout(w as f32, ph as f32);
            let tent_base = canvas.pixel((w as f32 * 0.27) as i32 - 1, (lay.fire_y - 1.0) as i32).unwrap();
            let grass = canvas.pixel((w as f32 * 0.27) as i32 - 1, (lay.fire_y + 2.0) as i32).unwrap();
            assert_ne!(tent_base, grass, "carpa flotando en {w}x{h}");
            for pine in &fire.near {
                let x = (pine.x * w as f32) as i32;
                if (0..w as i32).contains(&x) {
                    let bottom = canvas.pixel(x, ph as i32 - 1).unwrap();
                    assert!(0.3 * bottom.0 + 0.6 * bottom.1 + 0.1 * bottom.2 < 0.2, "pino sin tronco en {w}x{h}: {bottom:?}");
                }
            }
        }
    }
}

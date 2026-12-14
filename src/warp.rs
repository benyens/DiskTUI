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
//! Dibujada como pixel art (método pixelcore): el resplandor del túnel en anillos, aros
//! tenues del túnel que pasan siempre (y los del pulso, más claros), rayas de un px en tres
//! tonos (cola, cuerpo y cabeza) y la cabina con borde de luz, remaches, un radar que barre
//! a saltos y un indicador de velocidad.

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
    /// Lo recorrido, para los aros del túnel.
    travel: f32,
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
        Warp { scenery, rng, time: 0.0, bands: Bands::default(), stars, speed: 0.3, boost: 0.0, jump: 0.0, rings: Vec::new(), hue: 0.0, hue_target: 0.0, roll: 0.0, lights: [0.0; 3], travel: 0.0 }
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
        self.travel = (self.travel + pace * dt) % 1000.0;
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
        let flash = (0.6 * self.jump * self.jump * 3.0).round() / 3.0;
        let level = (self.bands.level.min(1.0) * 2.0).round() / 2.0;
        // Fondo: casi negro, con el resplandor del túnel al centro en cuatro anillos.
        canvas.clear(|x, y| {
            let (dx, dy) = ((x as f32 + 0.5 - cx) / w, (y as f32 + 0.5 - cy) / h);
            let r = (dx * dx * 2.0 + dy * dy * 2.0).sqrt();
            let core = ((1.0 - r * 2.2).max(0.0) * 4.0).ceil() / 4.0;
            Rgb(0.01, 0.01, 0.03).add(tunnel, 0.25 * core * core * (0.7 + 0.3 * level)).mix(Rgb::WHITE, flash)
        });
        let (sin, cos) = self.roll.sin_cos();
        let pace = self.speed * (1.0 + 2.0 * self.boost + 4.0 * self.jump);
        // La raya es proporcional a la distancia: así las cercanas no cruzan toda la pantalla.
        let streak = (0.06 + 0.45 * pace).min(1.2);
        let project = |x: f32, y: f32, z: f32| -> (f32, f32) {
            let (rx, ry) = (x * cos - y * sin, x * sin + y * cos);
            (cx + rx / z * focus * 1.9, cy + ry / z * focus)
        };
        // Un aro de un px, sin huecos: tantos pasos como px tiene el contorno.
        let ring = |canvas: &mut Canvas, z: f32, color: Rgb| {
            let (r_x, r_y) = (0.9 / z * focus * 1.9, 0.9 / z * focus);
            if r_y > h * 1.5 || r_y < 1.0 {
                return;
            }
            let steps = ((r_x + r_y) * 4.0) as i32;
            for s in 0..steps {
                let a = s as f32 / steps as f32 * std::f32::consts::TAU + self.roll;
                canvas.solid((cx + a.cos() * r_x).round() as i32, (cy + a.sin() * r_y).round() as i32, color);
            }
        };
        // Aros tenues del túnel, que pasan siempre; los del pulso, más claros (dos tonos según
        // lo lejos que vienen).
        for i in 0..4 {
            let z = 1.0 - ((self.travel * 0.8 + i as f32 / 4.0) % 1.0) * 0.85;
            ring(canvas, z, Rgb(0.02, 0.02, 0.05).add(tunnel, if z < 0.5 { 0.16 } else { 0.09 }));
        }
        for &z in &self.rings {
            let fade = (1.0 - z).min(z * 3.0).clamp(0.0, 1.0);
            if fade > 0.15 {
                ring(canvas, z, tunnel.scale(if fade > 0.5 { 0.75 } else { 0.45 }).add(Rgb::WHITE, 0.15));
            }
        }
        // Estrellas en rayas de un px: cola, cuerpo y cabeza en tres tonos de su color (azulado,
        // cálido o rosado); las cercanas, más claras y con la cabeza de 2 × 2.
        let sets = [
            [Rgb(0.16, 0.22, 0.45), Rgb(0.50, 0.66, 1.0), Rgb(0.92, 0.96, 1.0)],
            [Rgb(0.36, 0.26, 0.15), Rgb(1.0, 0.82, 0.52), Rgb(1.0, 0.97, 0.88)],
            [Rgb(0.38, 0.15, 0.34), Rgb(1.0, 0.58, 0.84), Rgb(1.0, 0.92, 0.97)],
        ];
        for s in &self.stars {
            let (x1, y1) = project(s.x, s.y, s.z);
            let (x0, y0) = project(s.x, s.y, (s.z * (1.0 + streak)).min(1.2));
            let near = (1.0 - s.z).powi(2);
            let set = sets[if s.tint < 0.55 { 0 } else if s.tint < 0.8 { 1 } else { 2 }];
            let dim = if near > 0.5 { 1.0 } else { 0.7 };
            let n = (x1 - x0).abs().max((y1 - y0).abs()).round().max(1.0) as i32;
            for k in 0..=n {
                let t = k as f32 / n as f32;
                let tone = if t > 0.85 { set[2] } else if t > 0.45 { set[1] } else { set[0] };
                let (x, y) = ((x0 + (x1 - x0) * t).round() as i32, (y0 + (y1 - y0) * t).round() as i32);
                canvas.solid(x, y, tone.scale(dim));
            }
            if near > 0.7 {
                let (x, y) = (x1.round() as i32, y1.round() as i32);
                for (dx, dy) in [(1, 0), (0, 1), (1, 1)] {
                    canvas.solid(x + dx, y + dy, set[2]);
                }
            }
        }
        // Cabina: marco arriba con remaches, parantes en diagonal con el borde que mira al
        // túnel iluminado, y el tablero con su canto de luz.
        let frame = Rgb(0.05, 0.05, 0.08);
        let rim = Rgb(0.16, 0.16, 0.22).add(tunnel, 0.10);
        let top = (h * 0.04).max(1.0) as i32;
        for y in 0..top {
            for x in 0..canvas.w as i32 {
                let bolt = top >= 3 && y == top / 2 && x % 12 == 6;
                canvas.solid(x, y, if y == top - 1 { rim } else if bolt { Rgb(0.20, 0.20, 0.25) } else { frame });
            }
        }
        let thick = (w * 0.025).max(2.0);
        for y in top..h as i32 {
            let k = y as f32 / h;
            let left = w * 0.10 * (1.0 - k);
            let inner = (left + thick) as i32;
            for x in 0..inner {
                canvas.solid(x, y, if x == inner - 1 { rim } else { frame });
            }
            for x in (w - left - thick) as i32..canvas.w as i32 {
                canvas.solid(x, y, if x == (w - left - thick) as i32 { rim } else { frame });
            }
        }
        let dash = h * 0.80;
        for x in 0..canvas.w as i32 {
            let u = (x as f32 + 0.5 - cx) / (w / 2.0);
            let edge = (dash + u * u * h * 0.06).round() as i32;
            for y in edge..h as i32 {
                let c = if y == edge {
                    rim
                } else if y == edge + 1 {
                    Rgb(0.08, 0.08, 0.11)
                } else {
                    frame
                };
                canvas.solid(x, y, c);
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
        // Radar: un círculo verde con su borde, la aguja que barre a saltos (8 veces por
        // segundo) con un rastro, y un punto por cada anillo que viene.
        let rr = (h * 0.065).round();
        if rr >= 3.0 {
            let (rx, ry) = ((w * 0.13).round(), (dash + h * 0.11).round());
            let held = (self.time * 8.0).floor() / 8.0;
            let sweep = held * 2.5;
            for y in -rr as i32..=rr as i32 {
                for x in -rr as i32..=rr as i32 {
                    let d = ((x * x + y * y) as f32).sqrt();
                    if d > rr + 0.4 {
                        continue;
                    }
                    let mut c = if d > rr - 0.6 { Rgb(0.10, 0.32, 0.18) } else { Rgb(0.02, 0.09, 0.05) };
                    let a = (y as f32).atan2(x as f32);
                    let behind = (sweep - a).rem_euclid(std::f32::consts::TAU);
                    if d <= rr - 0.6 {
                        if behind < 0.25 {
                            c = Rgb(0.30, 1.0, 0.50);
                        } else if behind < 0.8 {
                            c = Rgb(0.08, 0.40, 0.20);
                        }
                    }
                    canvas.solid(rx as i32 + x, ry as i32 + y, c);
                }
            }
            for &z in &self.rings {
                let d = (z * (rr - 1.5)).round() as i32;
                canvas.solid(rx as i32, ry as i32 - d, Rgb(0.7, 1.0, 0.8));
            }
        }
        // Indicador de velocidad: una barra que sube de verde a amarillo y rojo.
        let bar = (h * 0.13).round();
        if bar >= 4.0 {
            let (bx, by) = ((w * 0.87).round() as i32, (dash + h * 0.04 + bar).round() as i32);
            let fill = (pace / 3.0).clamp(0.0, 1.0) * bar;
            for k in 0..bar as i32 {
                let t = k as f32 / bar;
                let on = (k as f32) < fill.round();
                let c = if t > 0.75 {
                    Rgb(1.0, 0.30, 0.25)
                } else if t > 0.45 {
                    Rgb(1.0, 0.80, 0.30)
                } else {
                    Rgb(0.35, 1.0, 0.50)
                };
                let c = if on { c } else { c.scale(0.15) };
                canvas.solid(bx, by - k, c);
                canvas.solid(bx + 1, by - k, c);
            }
        }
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

//! Escena "ventana": una noche de lluvia mirada desde adentro, por una ventana.
//!
//! Afuera, la ciudad desenfocada: luces redondas (bokeh) que respiran con los graves y autos
//! que pasan por la calle. En el vidrio, gotas quietas y otras que resbalan en cada pulso,
//! a tirones, dejando un surco limpio en el empañado. El vidrio se empaña de a poco con la
//! canción; un click lo limpia con un círculo que vuelve a empañarse. En el alféizar, una
//! vela que tiembla con el volumen y una planta. En el clímax, un relámpago afuera.
//!
//! Con el pase de pixel art (método pixelcore): todo el cuadro a escalones fijos de color.

use crate::analysis::Bands;
use crate::canvas::Canvas;
use crate::color::Rgb;
use crate::palette::Palette;
use crate::plant::{Rng, smoothstep};
use crate::scene::{Frame, Scene};
use crate::scenery::Scenery;

const MAX_SLIDERS: usize = 24;
const MAX_WIPES: usize = 6;

fn hash(a: u32, b: u32) -> f32 {
    let mut h = a.wrapping_mul(0x9E37_79B1).wrapping_add(b.wrapping_mul(0x85EB_CA77)).wrapping_add(0x68E3_1DA4);
    h ^= h >> 16;
    h = h.wrapping_mul(0x85EB_CA6B);
    h ^= h >> 13;
    h = h.wrapping_mul(0xC2B2_AE35);
    h ^= h >> 16;
    h as f32 / u32::MAX as f32
}

/// Una gota que resbala por el vidrio, en fracciones del lienzo.
struct Slider {
    x: f32,
    y: f32,
    /// Tamaño en píxeles (1 a 3).
    size: f32,
    /// Para avanzar a tirones: cuánto le queda quieta.
    hold: f32,
    /// Por dónde pasó, para el surco limpio: (y, edad).
    trail: Vec<(f32, f32)>,
}

/// Una luz desenfocada de la ciudad, ya medida en píxeles.
struct Bokeh {
    x: f32,
    y: f32,
    r: f32,
    color: Rgb,
    alpha: f32,
}

/// Un círculo limpio en el empañado, hecho con un click.
struct Wipe {
    x: f32,
    y: f32,
    age: f32,
}

pub struct Window {
    pub scenery: Scenery,
    rng: Rng,
    time: f32,
    progress: f32,
    bands: Bands,
    /// Graves suavizados: hacen respirar las luces de afuera.
    breath: f32,
    flash: f32,
    sliders: Vec<Slider>,
    wipes: Vec<Wipe>,
    seed: u32,
}

impl Window {
    pub fn new(seed: u64) -> Self {
        let mut scenery = Scenery::new(seed ^ 0x3D0F_0001);
        scenery.bare = true;
        let mut rng = Rng::new(seed ^ 0x3D0F_A1A5);
        let seed = (rng.next() * 1e6) as u32;
        Window { scenery, rng, time: 0.0, progress: 0.0, bands: Bands::default(), breath: 0.0, flash: 0.0, sliders: Vec::new(), wipes: Vec::new(), seed }
    }

    /// Cuánto empañado hay (0 a 1): crece con la canción.
    fn fog_level(&self) -> f32 {
        0.25 + 0.55 * self.progress
    }

    fn drip(&mut self) {
        if self.sliders.len() >= MAX_SLIDERS {
            return;
        }
        let x = self.rng.range(0.05, 0.95);
        let y = self.rng.range(0.05, 0.4);
        let size = self.rng.range(1.0, 3.0);
        self.sliders.push(Slider { x, y, size, hold: 0.0, trail: Vec::new() });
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
        self.breath += (b.bass.min(1.0) - self.breath) * (1.0 - (-dt / 0.4).exp());
        self.flash *= (-dt / 0.25).exp();
        if f.playing {
            if b.climax {
                self.flash = 1.0;
                for _ in 0..4 {
                    self.drip();
                }
            }
            if b.beat && self.rng.next() < 0.35 + 0.5 * b.intensity.min(1.0) {
                self.drip();
            }
        }
        // Las gotas bajan a tirones: un rato quietas, un tramo rápido.
        for s in &mut self.sliders {
            if s.y >= 0.86 {
                // Llegó al alféizar: queda solo el surco, que se va empañando.
            } else if s.hold > 0.0 {
                s.hold -= dt;
            } else {
                s.y += dt * (0.08 + 0.05 * s.size);
                s.trail.push((s.y, 0.0));
                if self.rng.next() < dt * 2.5 {
                    s.hold = self.rng.range(0.1, 0.9);
                }
            }
            for t in &mut s.trail {
                t.1 += dt;
            }
            s.trail.retain(|t| t.1 < 6.0);
        }
        self.sliders.retain(|s| s.y < 0.86 || !s.trail.is_empty());
        for wipe in &mut self.wipes {
            wipe.age += dt;
        }
        self.wipes.retain(|w| w.age < 25.0);
        self.scenery.update(dt, b, Some(self.progress), f.playing, 1.0, &[]);
    }

    /// Las luces de la ciudad, medidas para este tamaño. Se calculan una vez por cuadro.
    fn bokeh(&self, w: f32, h: f32, pal: &Palette) -> Vec<Bokeh> {
        let scale = h / 60.0;
        let warm = [Rgb(1.0, 0.75, 0.40), Rgb(1.0, 0.55, 0.30), Rgb(0.95, 0.95, 0.85), Rgb(0.95, 0.30, 0.30), Rgb(0.35, 0.80, 0.85)];
        let breath = 0.75 + 0.35 * self.breath;
        let mut lights: Vec<Bokeh> = (0..36u32)
            .map(|i| Bokeh {
                x: hash(self.seed ^ i, 1) * w,
                y: (0.35 + 0.5 * hash(self.seed ^ i, 2)) * h,
                r: (2.0 + 5.0 * hash(self.seed ^ i, 3)) * scale,
                color: if i % 7 == 0 { pal.accent.mix(Rgb::WHITE, 0.3) } else { warm[(hash(i, self.seed) * 5.0) as usize % 5] },
                alpha: (0.18 + 0.25 * hash(self.seed ^ i, 4)) * breath,
            })
            .collect();
        // Autos que pasan por la calle: un par de luces grandes y borrosas cada uno.
        for car in 0..2u32 {
            let speed = 0.05 + 0.03 * car as f32;
            let cx = ((self.time * speed + hash(self.seed, 10 + car)).fract() * 1.4 - 0.2) * w;
            let color = if car == 0 { Rgb(1.0, 0.95, 0.8) } else { Rgb(1.0, 0.25, 0.2) };
            for ox in [0.0, 7.0 * scale] {
                lights.push(Bokeh { x: cx + ox, y: 0.80 * h, r: 4.5 * scale, color, alpha: 0.35 });
            }
        }
        lights
    }

    /// La ciudad de afuera, desenfocada, en el píxel (x, y).
    fn outside(&self, x: f32, y: f32, h: f32, lights: &[Bokeh]) -> Rgb {
        let v = y / h;
        let mut c = Rgb(0.03, 0.04, 0.09).mix(Rgb(0.11, 0.11, 0.19), smoothstep(0.0, 0.9, v)).add(Rgb(0.30, 0.16, 0.10), 0.35 * smoothstep(0.5, 1.0, v));
        c = c.add(Rgb(0.8, 0.85, 1.0), 0.45 * self.flash * (1.0 - v));
        // Círculos suaves con el borde algo más claro, como en una foto desenfocada.
        for l in lights {
            let (dx, dy) = (x - l.x, y - l.y);
            if dx.abs() > l.r || dy.abs() > l.r {
                continue;
            }
            let d = (dx * dx + dy * dy).sqrt() / l.r;
            if d < 1.0 {
                c = c.mix(l.color, l.alpha * (0.7 + 0.3 * d * d));
            }
        }
        c
    }
}

impl Scene for Window {
    fn update(&mut self, frame: &Frame, _w: usize, _h: usize) {
        self.advance(frame);
    }

    fn draw(&self, canvas: &mut Canvas, pal: &Palette) {
        let (w, h) = (canvas.w as f32, canvas.px_h() as f32);
        if w < 2.0 || h < 2.0 {
            return;
        }
        let frame_t = (h * 0.05).max(1.5);
        let sill = h * 0.86;
        let mullion_x = w * 0.5;
        let transom_y = h * 0.42;
        let fog = self.fog_level();
        let t = self.time;
        // Vela en el alféizar: su luz tiñe el marco y el vidrio cercano.
        let candle = (w * 0.74, sill - 1.0);
        let flicker = 0.85 + 0.15 * (t * 9.0).sin() * (t * 5.3 + 1.0).cos() + 0.15 * self.bands.level.min(1.0);
        let warmth = |x: f32, y: f32| -> f32 {
            let d = ((x - candle.0).powi(2) + ((y - candle.1) * 1.4).powi(2)).sqrt() / (h * 0.45);
            (1.0 - d).max(0.0).powi(2) * flicker
        };
        let wood = Rgb(0.09, 0.06, 0.05);
        let fog_color = Rgb(0.50, 0.53, 0.60);
        let lights = self.bokeh(w, h, pal);
        // Marco, travesaño y parteluz: lo que no es vidrio.
        let is_frame = |x: f32, y: f32| {
            x < frame_t || x > w - frame_t || y < frame_t || (y > sill - frame_t * 0.5) || (x - mullion_x).abs() < frame_t * 0.4 || (y - transom_y).abs() < frame_t * 0.35
        };
        canvas.clear(|xi, yi| {
            let (x, y) = (xi as f32 + 0.5, yi as f32 + 0.5);
            let glow = warmth(x, y);
            if is_frame(x, y) {
                let edge = if y > sill - frame_t * 0.5 && y < sill + 1.0 { 1.6 } else { 1.0 };
                return wood.scale(edge).add(Rgb(1.0, 0.6, 0.3), 0.30 * glow);
            }
            let mut c = self.outside(x, y, h, &lights);
            // Empañado: más abajo, más empañado; los surcos de las gotas y los clicks lo
            // limpian.
            let mut mist = fog * smoothstep(transom_y * 0.6, sill, y) + 0.15 * fog;
            for wipe in &self.wipes {
                let (dx, dy) = ((x - wipe.x * w) / (h * 0.12), (y - wipe.y * h) / (h * 0.12));
                let inside = (1.0 - (dx * dx + dy * dy).sqrt()).clamp(0.0, 0.4) / 0.4;
                mist *= 1.0 - inside * (1.0 - wipe.age / 25.0);
            }
            c = c.mix(fog_color.scale(0.45 + 0.25 * glow), mist.min(0.85) * 0.6);
            c.add(Rgb(1.0, 0.6, 0.3), 0.10 * glow)
        });
        // Surcos limpios de las gotas que bajaron: el empañado se abre en una línea.
        for s in &self.sliders {
            let x = (s.x * w) as i32;
            for &(ty, age) in &s.trail {
                let k = (1.0 - age / 6.0).max(0.0);
                let y = ty * h;
                if y > sill - frame_t * 0.5 {
                    continue;
                }
                let clear = self.outside(x as f32, y, h, &lights);
                canvas.paint(x, y as i32, clear, 0.6 * k);
            }
        }
        // Gotas quietas en el vidrio: puntitos que reflejan la luz de afuera, al revés.
        let scale = h / 60.0;
        let count = (w * h * 0.012) as u32;
        for i in 0..count {
            let x = hash(self.seed ^ i, 20) * w;
            let y = hash(self.seed ^ i, 21) * sill;
            if is_frame(x, y) {
                continue;
            }
            let flipped = self.outside(x, h - y * 0.5, h, &lights);
            let c = flipped.add(Rgb::WHITE, 0.18);
            canvas.paint(x as i32, y as i32, c, 0.7);
            if hash(i, 22) < 0.25 * scale {
                canvas.paint(x as i32 + 1, y as i32, c.scale(0.8), 0.5);
            }
        }
        // Las gotas que resbalan: más grandes, con un brillo.
        for s in &self.sliders {
            let (x, y) = (s.x * w, s.y * h);
            if y > sill - frame_t * 0.5 {
                continue;
            }
            if is_frame(x, y) {
                continue;
            }
            // Una gota es un óvalo algo más alto que ancho: refleja la calle al revés, más
            // clara, con un brillo arriba.
            let (rx, ry) = ((s.size * scale * 0.45).max(0.8), (s.size * scale * 0.65).max(1.2));
            let c = self.outside(x, h - y * 0.5, h, &lights).add(Rgb::WHITE, 0.15);
            for dy in -(ry.ceil() as i32)..=ry.ceil() as i32 {
                for dx in -(rx.ceil() as i32)..=rx.ceil() as i32 {
                    let (u, v) = ((dx as f32 + 0.5) / (rx + 0.5), (dy as f32 + 0.5) / (ry + 0.5));
                    if u * u + v * v <= 1.0 {
                        canvas.solid(x as i32 + dx, y as i32 + dy, c.scale(1.0 - 0.25 * v.max(0.0)));
                    }
                }
            }
            canvas.paint(x as i32, y as i32 - ry as i32, Rgb(0.95, 0.95, 1.0), 0.6);
        }
        // Lluvia lejana afuera: rayitas finas.
        let rain = (w * h * (0.002 + 0.004 * self.bands.intensity.min(1.0))) as u32;
        for i in 0..rain {
            let x = hash(i, 31) * w;
            let y = ((hash(i, 32) + t * (0.8 + hash(i, 33))) % 1.0) * sill;
            if !is_frame(x, y) {
                canvas.paint(x as i32, y as i32, Rgb(0.6, 0.65, 0.8), 0.12);
            }
        }
        // Alféizar: la planta a la izquierda y la vela a la derecha.
        let pot_x = w * 0.18;
        let pot_w = (4.0 * scale).max(3.0);
        for dy in 0..(4.0 * scale).max(3.0) as i32 {
            let half = pot_w / 2.0 - dy as f32 * 0.15;
            for dx in -(half as i32)..=half as i32 {
                canvas.solid(pot_x as i32 + dx, (sill - 1.0) as i32 - dy, Rgb(0.45, 0.22, 0.14).add(Rgb(1.0, 0.6, 0.3), 0.2 * warmth(pot_x, sill)));
            }
        }
        for leaf in 0..6 {
            let a = -std::f32::consts::PI * (0.15 + 0.7 * leaf as f32 / 5.0);
            let len = (6.0 + 3.0 * hash(self.seed, 40 + leaf)) * scale;
            let sway = (t * 0.7 + leaf as f32).sin() * 0.05;
            for k in 0..len as i32 {
                let kk = k as f32 / len;
                let x = pot_x + (a + sway).cos() * k as f32;
                let y = sill - 4.0 * scale - (a + sway).sin().abs() * k as f32 + kk * kk * len * 0.3;
                canvas.solid(x as i32, y as i32, Rgb(0.10, 0.22, 0.12).add(Rgb(1.0, 0.6, 0.3), 0.15 * warmth(x, y)));
            }
        }
        let (cx, cy) = candle;
        let tall = (5.0 * scale).max(3.0) as i32;
        for dy in 0..tall {
            canvas.solid(cx as i32, cy as i32 - dy, Rgb(0.92, 0.88, 0.78));
            canvas.solid(cx as i32 + 1, cy as i32 - dy, Rgb(0.82, 0.78, 0.70));
        }
        let flame_y = cy as i32 - tall - 1;
        canvas.solid(cx as i32, flame_y, Rgb(1.0, 0.85, 0.4).scale(flicker.min(1.0)));
        canvas.solid(cx as i32, flame_y - 1, Rgb(1.0, 0.6, 0.2).scale(flicker.min(1.0)));
        let reach = (h * 0.06).max(3.0) as i32;
        for dy in -reach..=reach {
            for dx in -reach..=reach {
                let d = ((dx * dx + dy * dy) as f32).sqrt() / reach as f32;
                if d < 1.0 && d > 0.15 {
                    canvas.paint(cx as i32 + dx, flame_y + dy, Rgb(1.0, 0.65, 0.3), 0.18 * (1.0 - d) * flicker);
                }
            }
        }
        // Todo a escalones fijos de color (los glifos y el Braille quedan aparte).
        for c in canvas.pixels_mut() {
            *c = c.posterize();
        }
    }

    fn new_track(&mut self) {
        self.wipes.clear();
        self.scenery.fade();
    }

    /// Un click limpia el vidrio empañado con un círculo (que se vuelve a empañar de a poco).
    fn poke(&mut self, x: f32, y: f32) {
        if self.wipes.len() >= MAX_WIPES {
            self.wipes.remove(0);
        }
        self.wipes.push(Wipe { x, y, age: 0.0 });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(s: &mut Window, bands: &Bands, progress: f32, seconds: f32) {
        for _ in 0..(seconds * 60.0) as usize {
            s.update(&Frame { dt: 1.0 / 60.0, bands, progress: Some(progress), song_len: 180.0, playing: true }, 120, 34);
        }
    }

    #[test]
    fn drops_slide_down_and_leave_a_trail() {
        let mut s = Window::new(1);
        run(&mut s, &Bands { climax: true, ..Bands::default() }, 0.5, 1.0 / 60.0);
        assert_eq!(s.sliders.len(), 4);
        let start: Vec<f32> = s.sliders.iter().map(|d| d.y).collect();
        run(&mut s, &Bands::default(), 0.5, 3.0);
        for (d, y0) in s.sliders.iter().zip(start) {
            assert!(d.y > y0, "bajó");
            assert!(!d.trail.is_empty());
        }
        assert!(s.flash < 0.01);
    }

    #[test]
    fn the_glass_fogs_up_with_the_song_and_a_click_clears_it() {
        let mut s = Window::new(2);
        run(&mut s, &Bands::default(), 0.05, 0.1);
        let early = s.fog_level();
        run(&mut s, &Bands::default(), 0.95, 0.1);
        assert!(s.fog_level() > early + 0.4);
        let pal = Palette::default();
        let mut before = Canvas::new(60, 20);
        s.draw(&mut before, &pal);
        s.poke(0.3, 0.7);
        let mut after = Canvas::new(60, 20);
        s.draw(&mut after, &pal);
        assert!(before.to_image() != after.to_image());
    }

    #[test]
    fn draws_at_any_size() {
        let mut s = Window::new(3);
        let bands = Bands { level: 1.0, bass: 1.0, intensity: 1.0, beat: true, climax: true, ..Bands::default() };
        run(&mut s, &bands, 0.7, 2.0);
        s.poke(0.5, 0.5);
        for (w, h) in [(1, 1), (3, 2), (20, 5), (80, 24), (220, 60)] {
            let mut canvas = Canvas::new(w, h);
            s.draw(&mut canvas, &Palette::default());
        }
    }
}

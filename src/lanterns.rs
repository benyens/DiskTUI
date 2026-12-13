//! Escena "linternas": de noche, junto a un lago, la gente suelta linternas de papel.
//!
//! En cada pulso sale alguna desde la orilla y sube despacio. Mientras sube se aleja: se
//! achica, se mece con el viento y termina como una estrella más. El lago refleja el cielo
//! y cada linterna, con un temblor de agua. Sobre el lago también flotan farolitos. A
//! medida que avanza la canción el cielo se llena; en el clímax se suelta una tanda grande.
//! En la otra orilla titilan las luces de un pueblo.
//!
//! Con el pase de pixel art (método pixelcore): todo el cuadro a escalones fijos de color.

use crate::analysis::Bands;
use crate::canvas::Canvas;
use crate::color::Rgb;
use crate::palette::Palette;
use crate::plant::{Rng, smoothstep};
use crate::scene::{Frame, Scene};
use crate::scenery::Scenery;

/// Dónde empieza el lago (la otra orilla), como fracción del alto.
const SHORE: f32 = 0.62;
/// Dónde termina el lago y empieza la orilla de este lado.
const NEAR: f32 = 0.90;
const MAX_SKY: usize = 140;
const MAX_FLOATING: usize = 12;

fn hash(a: u32, b: u32) -> f32 {
    let mut h = a.wrapping_mul(0x9E37_79B1).wrapping_add(b.wrapping_mul(0x85EB_CA77)).wrapping_add(0x68E3_1DA4);
    h ^= h >> 16;
    h = h.wrapping_mul(0x85EB_CA6B);
    h ^= h >> 13;
    h = h.wrapping_mul(0xC2B2_AE35);
    h ^= h >> 16;
    h as f32 / u32::MAX as f32
}

struct Lantern {
    /// Posición en fracciones del lienzo.
    x: f32,
    y: f32,
    /// Cercanía: 1 recién soltada, baja mientras se aleja.
    depth: f32,
    /// Fase del parpadeo de la llama y del vaivén.
    phase: f32,
    /// Un poco de color propio: algunas son más rosadas, otras más amarillas.
    tint: f32,
    age: f32,
}

pub struct Lanterns {
    pub scenery: Scenery,
    rng: Rng,
    time: f32,
    progress: f32,
    bands: Bands,
    sky: Vec<Lantern>,
    floating: Vec<Lantern>,
    seed: u32,
}

impl Lanterns {
    pub fn new(seed: u64) -> Self {
        let mut scenery = Scenery::new(seed ^ 0x1A77_0001);
        scenery.bare = true;
        let mut rng = Rng::new(seed ^ 0x1A77_E4A5);
        let seed = (rng.next() * 1e6) as u32;
        let mut l = Lanterns { scenery, rng, time: 0.0, progress: 0.0, bands: Bands::default(), sky: Vec::new(), floating: Vec::new(), seed };
        l.set_afloat();
        // Algunas ya en el cielo, para no empezar con el cielo vacío.
        for _ in 0..12 {
            let x = l.rng.range(0.1, 0.9);
            let depth = l.rng.range(0.15, 0.6);
            let y = NEAR - (1.0 - depth) * l.rng.range(0.5, 0.85);
            l.release(x, y.max(0.05), depth);
        }
        l
    }

    fn set_afloat(&mut self) {
        self.floating.clear();
        for _ in 0..6 {
            let (x, y) = (self.rng.range(0.05, 0.95), self.rng.range(SHORE + 0.04, NEAR - 0.02));
            self.float_at(x, y);
        }
    }

    fn float_at(&mut self, x: f32, y: f32) {
        if self.floating.len() >= MAX_FLOATING {
            self.floating.remove(0);
        }
        let depth = 0.35 + 0.65 * ((y - SHORE) / (NEAR - SHORE)).clamp(0.0, 1.0);
        let (phase, tint) = (self.rng.range(0.0, std::f32::consts::TAU), self.rng.next());
        self.floating.push(Lantern { x, y, depth, phase, tint, age: 0.0 });
    }

    /// Suelta una linterna al cielo desde (x, y).
    fn release(&mut self, x: f32, y: f32, depth: f32) {
        if self.sky.len() >= MAX_SKY {
            // Las más lejanas ya casi no se ven: se van primero.
            if let Some(i) = self.sky.iter().enumerate().min_by(|a, b| a.1.depth.total_cmp(&b.1.depth)).map(|(i, _)| i) {
                self.sky.remove(i);
            }
        }
        let (phase, tint) = (self.rng.range(0.0, std::f32::consts::TAU), self.rng.next());
        self.sky.push(Lantern { x, y, depth, phase, tint, age: 0.0 });
    }

    fn release_from_shore(&mut self) {
        let x = self.rng.range(0.08, 0.92);
        let y = self.rng.range(NEAR + 0.01, 0.97);
        self.release(x, y, 1.0);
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
        if f.playing {
            if b.climax {
                for _ in 0..18 {
                    self.release_from_shore();
                }
            } else if b.beat && self.rng.next() < 0.35 + 0.35 * b.intensity.min(1.0) + 0.3 * self.progress {
                self.release_from_shore();
            }
        }
        let wind = self.scenery.wind();
        for l in &mut self.sky {
            l.age += dt;
            // Sube y se aleja: mientras más lejos, más lento se ve y más chica.
            l.depth = (l.depth * (-dt / 25.0).exp()).max(0.04);
            l.y -= dt * 0.035 * (0.3 + l.depth);
            l.x += dt * (0.004 + 0.02 * wind) * l.depth + (self.time * 0.6 + l.phase).sin() * 0.0004 * l.depth;
        }
        self.sky.retain(|l| l.y > 0.01 && l.x > -0.05 && l.x < 1.05);
        for l in &mut self.floating {
            l.age += dt;
            l.x += dt * (0.003 + 0.006 * wind) * l.depth;
            if l.x > 1.05 {
                l.x -= 1.1;
            }
        }
        self.scenery.update(dt, b, Some(self.progress), f.playing, 1.0, &[]);
    }

    fn lantern_color(&self, l: &Lantern, pal: &Palette) -> Rgb {
        let warm = Rgb(1.0, 0.58, 0.22).mix(Rgb(1.0, 0.78, 0.35), l.tint);
        let warm = if l.tint > 0.8 { warm.mix(pal.petal_light, 0.35) } else { warm };
        let flicker = 0.85 + 0.15 * (self.time * 7.0 + l.phase * 3.0).sin() * (self.time * 3.1 + l.phase).cos();
        warm.scale(flicker)
    }

    /// Una linterna: un farol de papel algo más ancho arriba, con la llama abajo y un halo.
    fn draw_lantern(&self, canvas: &mut Canvas, cx: f32, cy: f32, size: f32, color: Rgb, alpha: f32) {
        if size < 1.4 {
            canvas.paint(cx as i32, cy as i32, color.add(Rgb::WHITE, 0.2), alpha);
            if size > 0.8 {
                canvas.paint(cx as i32, cy as i32 + 1, color.scale(0.7), alpha * 0.6);
            }
            return;
        }
        let tall = (size * 1.25).round() as i32;
        for dy in 0..tall {
            let k = dy as f32 / tall.max(1) as f32;
            let half = size * (0.48 - 0.12 * k);
            for dx in -(half.round() as i32)..=(half.round() as i32) - 1 {
                // Más claro abajo, donde está la llama, y en el centro.
                let inner = 1.0 - (dx as f32 + 0.5).abs() / half.max(0.5);
                let c = color.scale(0.75 + 0.25 * inner).add(Rgb(1.0, 0.9, 0.6), 0.35 * k * inner);
                canvas.paint(cx as i32 + dx, (cy - tall as f32 / 2.0) as i32 + dy, c, alpha);
            }
        }
        // Halo suave alrededor.
        let reach = (size * 1.4).max(2.0);
        let r = reach as i32;
        for dy in -r..=r {
            for dx in -r..=r {
                let d = ((dx * dx + dy * dy) as f32).sqrt();
                if d > size * 0.6 && d < reach {
                    canvas.paint(cx as i32 + dx, cy as i32 + dy, color, 0.16 * alpha * (1.0 - d / reach));
                }
            }
        }
    }

    /// Cerros de la otra orilla, con las luces del pueblo.
    fn draw_far_shore(&self, canvas: &mut Canvas, h: f32) {
        let shore = (h * SHORE).floor();
        let s = self.seed as f32 * 0.001;
        let hill = Rgb(0.015, 0.015, 0.04);
        for x in 0..canvas.w as i32 {
            let u = x as f32 / h;
            let top = shore - h * (0.03 + 0.04 * ((u * 2.2 + s).sin() * 0.5 + 0.5) + 0.02 * (u * 6.1 - s).sin().abs());
            for y in top as i32..shore as i32 {
                canvas.solid(x, y, hill);
            }
            // Luces del pueblo: puntitos tibios justo sobre el agua, que titilan lento.
            if hash(x as u32 ^ self.seed, 3) < 0.07 {
                let y = shore as i32 - 1 - (hash(x as u32, 4) * h * 0.025) as i32;
                let on = hash(x as u32, (self.time * 0.3) as u32) < 0.9;
                if on {
                    canvas.solid(x, y, Rgb(1.0, 0.75, 0.4).scale(0.8));
                }
            }
        }
    }
}

impl Scene for Lanterns {
    fn update(&mut self, frame: &Frame, _w: usize, _h: usize) {
        self.advance(frame);
    }

    fn draw(&self, canvas: &mut Canvas, pal: &Palette) {
        let (w, h) = (canvas.w as f32, canvas.px_h() as f32);
        if w < 2.0 || h < 2.0 {
            return;
        }
        let shore = (h * SHORE).floor();
        let near = (h * NEAR).floor();
        // Siempre de noche, aunque el resto de las escenas siga el ánimo o el reloj: las
        // linternas solo lucen a oscuras. El cielo se entibia abajo con tanta luz.
        let t = self.time;
        let warmth = (self.sky.len() as f32 / MAX_SKY as f32).min(1.0);
        let sky = |v: f32| -> Rgb {
            Rgb(0.02, 0.03, 0.08)
                .mix(Rgb(0.09, 0.07, 0.17), smoothstep(0.2, 1.0, v))
                .add(Rgb(0.30, 0.14, 0.06), (0.10 + 0.25 * warmth) * smoothstep(0.55, 1.0, v))
                .mix(pal.bg_bottom, 0.04)
        };
        let (moon_x, moon_y, moon_r) = (w * 0.80, h * 0.16, (h * 0.05).max(1.5));
        canvas.clear(|x, y| {
            let (fx, fy) = (x as f32, y as f32);
            if fy < shore {
                let v = (fy / shore).min(1.0);
                let mut c = sky(v);
                // Luna menguante: un círculo al que se le come un lado.
                let (dx, dy) = (fx - moon_x, fy - moon_y);
                let d = (dx * dx + dy * dy).sqrt();
                let bite = ((dx + moon_r * 0.55).powi(2) + (dy - moon_r * 0.2).powi(2)).sqrt();
                if d < moon_r && bite > moon_r * 0.85 {
                    return Rgb(0.95, 0.92, 0.80);
                }
                if d < moon_r * 3.0 {
                    c = c.add(Rgb(0.5, 0.5, 0.6), 0.10 * (1.0 - d / (moon_r * 3.0)).powi(2));
                }
                if v < 0.85 && hash(x as u32 ^ self.seed, y as u32) < 0.012 {
                    let twinkle = hash(x as u32, (t * 0.4) as u32 + y as u32 * 13);
                    c = c.add(Rgb::WHITE, (0.2 + 0.45 * twinkle) * (1.0 - v));
                }
                return c;
            }
            let mirror = ((2.0 * shore - fy) / shore).clamp(0.0, 1.0);
            let ripple = ((fy * 1.7 + (fx * 0.15 + t * 0.6).sin() * 1.5).sin() * 0.5 + 0.5) * 0.06;
            sky(mirror).scale(0.7 + ripple * 1.5).mix(Rgb(0.04, 0.08, 0.18), 0.35)
        });
        // Reflejo de la luna: una estela que tiembla.
        let reflect = 2.0 * shore - moon_y;
        if reflect < near {
            for k in 0..((near - reflect) * 0.5) as i32 {
                let y = reflect as i32 + k;
                let wob = ((t * 1.5 + k as f32 * 0.9).sin() * 1.5) as i32;
                canvas.paint(moon_x as i32 + wob, y, Rgb(0.9, 0.88, 0.75), 0.25 * (1.0 - k as f32 / ((near - reflect) * 0.5)));
            }
        }
        self.draw_far_shore(canvas, h);
        let scale = h / 60.0;
        // Reflejos de las linternas del cielo en el lago: estelas que tiemblan.
        for l in &self.sky {
            let py = l.y * h;
            let ry = 2.0 * shore - py;
            if ry < shore + 1.0 || ry >= near {
                continue;
            }
            let color = self.lantern_color(l, pal);
            let size = (0.8 + 2.8 * l.depth) * scale;
            let wobble = (t * 2.0 + ry * 0.7 + l.phase).sin() * (0.5 + size * 0.3);
            let streak = (size * 0.8).max(1.0) as i32;
            for k in 0..streak {
                canvas.paint((l.x * w + wobble) as i32, ry as i32 + k, color, 0.45 * (1.0 - k as f32 / streak as f32) * l.depth.max(0.35));
            }
        }
        // Farolitos flotando, con su reflejo corto debajo.
        for l in &self.floating {
            let color = self.lantern_color(l, pal);
            let bob = (t * 1.3 + l.phase).sin() * 0.6;
            let (px, py) = (l.x * w, l.y * h + bob);
            let size = (1.0 + 2.0 * l.depth) * scale;
            for k in 1..(size * 1.5) as i32 + 2 {
                let wob = (t * 3.0 + k as f32 + l.phase).sin() * 0.7;
                canvas.paint((px + wob) as i32, py as i32 + k + 1, color, 0.3 * (1.0 - k as f32 / (size * 1.5 + 2.0)));
            }
            self.draw_lantern(canvas, px, py, size, color, 0.95);
        }
        // Orilla de este lado: tierra oscura y juncos.
        let ground = Rgb(0.02, 0.02, 0.04);
        for x in 0..canvas.w as i32 {
            let top = near + (x as f32 * 0.13 + self.seed as f32).sin() * 1.2 + (x as f32 * 0.05).sin() * 1.5;
            for y in top as i32..h as i32 {
                canvas.solid(x, y, ground);
            }
            if hash(x as u32 ^ self.seed, 11) < 0.18 {
                let tall = 2.0 + hash(x as u32, 12) * h * 0.06;
                let sway = (t * 0.9 + x as f32 * 0.3).sin() * 0.8;
                for k in 0..tall as i32 {
                    let lean = sway * k as f32 / tall;
                    canvas.solid(x + lean.round() as i32, top as i32 - k, ground);
                }
            }
        }
        // Las linternas del cielo, de la más lejana a la más cercana.
        let mut order: Vec<&Lantern> = self.sky.iter().collect();
        order.sort_by(|a, b| a.depth.total_cmp(&b.depth));
        for l in order {
            let color = self.lantern_color(l, pal);
            let size = (0.5 + 3.2 * l.depth) * scale;
            // Recién soltadas aparecen de a poco; las muy lejanas se apagan.
            let alpha = smoothstep(0.0, 1.5, l.age) * smoothstep(0.03, 0.15, l.depth);
            self.draw_lantern(canvas, l.x * w, l.y * h, size, color, alpha);
        }
        // Todo a escalones fijos de color (los glifos y el Braille quedan aparte).
        for c in canvas.pixels_mut() {
            *c = c.posterize();
        }
    }

    fn new_track(&mut self) {
        // Las del cielo siguen su camino; los farolitos del lago se renuevan.
        self.set_afloat();
        self.scenery.fade();
    }

    /// Un click suelta una linterna ahí: al cielo, o a flotar si es sobre el agua.
    fn poke(&mut self, x: f32, y: f32) {
        if y > SHORE && y < NEAR {
            self.float_at(x, y);
        } else {
            self.release(x, y.min(0.97), if y >= NEAR { 1.0 } else { 0.7 });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(l: &mut Lanterns, bands: &Bands, progress: f32, seconds: f32) {
        for _ in 0..(seconds * 60.0) as usize {
            l.update(&Frame { dt: 1.0 / 60.0, bands, progress: Some(progress), song_len: 180.0, playing: true }, 120, 34);
        }
    }

    #[test]
    fn lanterns_rise_shrink_and_drift_away() {
        let mut l = Lanterns::new(1);
        l.sky.clear();
        l.release(0.5, 0.95, 1.0);
        run(&mut l, &Bands::default(), 0.5, 20.0);
        let lantern = &l.sky[0];
        assert!(lantern.y < 0.6, "subió: {}", lantern.y);
        assert!(lantern.depth < 0.7, "se alejó: {}", lantern.depth);
    }

    #[test]
    fn a_climax_fills_the_sky() {
        let mut l = Lanterns::new(2);
        let before = l.sky.len();
        run(&mut l, &Bands { climax: true, ..Bands::default() }, 0.5, 1.0 / 60.0);
        assert_eq!(l.sky.len(), before + 18);
        for _ in 0..20 {
            run(&mut l, &Bands { climax: true, ..Bands::default() }, 0.5, 1.0 / 60.0);
        }
        assert!(l.sky.len() <= MAX_SKY);
    }

    #[test]
    fn beats_release_more_as_the_song_goes_on() {
        let count = |progress: f32| {
            let mut l = Lanterns::new(3);
            l.sky.clear();
            for _ in 0..200 {
                run(&mut l, &Bands { beat: true, ..Bands::default() }, progress, 1.0 / 60.0);
            }
            l.sky.len()
        };
        assert!(count(0.95) > count(0.05) + 20);
    }

    #[test]
    fn a_click_on_the_water_floats_and_in_the_sky_rises() {
        let mut l = Lanterns::new(4);
        let (sky, floating) = (l.sky.len(), l.floating.len());
        l.poke(0.5, 0.75);
        assert_eq!(l.floating.len(), floating + 1);
        l.poke(0.5, 0.3);
        assert_eq!(l.sky.len(), sky + 1);
    }

    #[test]
    fn draws_at_any_size() {
        let mut l = Lanterns::new(5);
        let bands = Bands { level: 1.0, intensity: 1.0, beat: true, climax: true, ..Bands::default() };
        run(&mut l, &bands, 0.7, 1.0);
        for (w, h) in [(1, 1), (3, 2), (20, 5), (80, 24), (220, 60)] {
            let mut canvas = Canvas::new(w, h);
            l.draw(&mut canvas, &Palette::default());
        }
    }
}

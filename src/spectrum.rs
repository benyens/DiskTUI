//! Escena "espectro": el analizador de toda la vida.
//!
//! Treinta y dos barras, de los graves (izquierda) a los agudos (derecha), hechas de
//! segmentos como las luces de un equipo de música, con una tapita que se queda arriba un
//! momento y después cae. Abajo, el reflejo en un piso brillante; arriba, el osciloscopio:
//! la forma de onda que suena, disparada en un cruce por cero para que se quede quieta.
//!
//! En los cambios de sección (o con un click) pasa a modo radial: las barras salen de un
//! círculo que late con el bajo, simétricas, y el osciloscopio se enrolla alrededor del
//! centro. El cambio de un modo al otro es un círculo que se abre desde el medio.
//!
//! Los datos vienen del análisis (`Bands::spectrum` y `Bands::wave`); aquí solo se
//! dibujan, con las tapitas y un poco de suavizado.

use std::f32::consts::{PI, TAU};

use crate::analysis::{SPECTRUM_BANDS, WAVE_POINTS};
use crate::canvas::Canvas;
use crate::color::Rgb;
use crate::palette::Palette;
use crate::plant::smoothstep;
use crate::scene::{Frame, Scene};
use crate::scenery::Scenery;

/// Cuánto se queda quieta una tapita antes de caer, en segundos.
const PEAK_HOLD: f32 = 0.45;
/// Aceleración de la caída de las tapitas (alto completo por segundo²).
const PEAK_GRAVITY: f32 = 2.8;
/// Duración del cambio de modo.
const SWITCH: f32 = 0.9;
/// Por sección, como mucho un cambio de modo cada tanto.
const MIN_BETWEEN: f32 = 24.0;

pub struct Spectrum {
    pub scenery: Scenery,
    time: f32,
    bars: [f32; SPECTRUM_BANDS],
    peaks: [f32; SPECTRUM_BANDS],
    hold: [f32; SPECTRUM_BANDS],
    fall: [f32; SPECTRUM_BANDS],
    wave: [f32; WAVE_POINTS],
    /// Modo radial (si no, barras).
    radial: bool,
    /// Avance del cambio de modo: 1 = terminado.
    switch: f32,
    since_switch: f32,
    /// Latido del bajo, para el círculo del modo radial.
    pulse: f32,
    /// Destello del clímax.
    flash: f32,
}

impl Spectrum {
    pub fn new(seed: u64) -> Self {
        let mut scenery = Scenery::new(seed ^ 0x5BEC_0001);
        scenery.bare = true;
        Spectrum {
            scenery,
            time: 0.0,
            bars: [0.0; SPECTRUM_BANDS],
            peaks: [0.0; SPECTRUM_BANDS],
            hold: [0.0; SPECTRUM_BANDS],
            fall: [0.0; SPECTRUM_BANDS],
            wave: [0.0; WAVE_POINTS],
            radial: seed.is_multiple_of(3),
            switch: 1.0,
            since_switch: 0.0,
            pulse: 0.0,
            flash: 0.0,
        }
    }

    fn toggle(&mut self) {
        self.radial = !self.radial;
        self.switch = 0.0;
        self.since_switch = 0.0;
    }

    fn advance(&mut self, f: &Frame) {
        let (dt, b) = (f.dt, f.bands);
        self.time += dt;
        self.since_switch += dt;
        self.switch = (self.switch + dt / SWITCH).min(1.0);
        for i in 0..SPECTRUM_BANDS {
            let target = if f.playing { b.spectrum[i] } else { 0.0 };
            // Sube al instante y cae con su propia gravedad (en pausa, todo baja).
            self.bars[i] = target.max(self.bars[i] - 2.4 * dt);
            if self.bars[i] >= self.peaks[i] {
                self.peaks[i] = self.bars[i];
                self.hold[i] = PEAK_HOLD;
                self.fall[i] = 0.0;
            } else if self.hold[i] > 0.0 {
                self.hold[i] -= dt;
            } else {
                self.fall[i] += PEAK_GRAVITY * dt;
                self.peaks[i] = (self.peaks[i] - self.fall[i] * dt).max(self.bars[i]);
            }
        }
        // El osciloscopio se suaviza un poco entre cuadros: menos temblor.
        let k = 1.0 - (-dt / 0.03).exp();
        for (w, target) in self.wave.iter_mut().zip(b.wave) {
            let target = if f.playing { target } else { 0.0 };
            *w += (target - *w) * k;
        }
        self.pulse *= (-dt / 0.18).exp();
        self.flash *= (-dt / 0.5).exp();
        if f.playing {
            if b.kick {
                self.pulse = 1.0;
            }
            if b.climax {
                self.flash = 1.0;
                if self.since_switch > 8.0 {
                    self.toggle();
                }
            } else if b.section && self.since_switch > MIN_BETWEEN {
                self.toggle();
            }
        }
        self.scenery.update(dt, b, f.progress, f.playing, 1.0, &[]);
    }

    /// Color de un segmento según su altura (0 abajo, 1 arriba).
    fn heat(f: f32, pal: &Palette) -> Rgb {
        let low = pal.petal.mix(Rgb::WHITE, 0.05);
        let mid = pal.petal_light.mix(pal.accent, 0.35).mix(Rgb::WHITE, 0.1);
        let high = pal.accent.mix(Rgb::WHITE, 0.3);
        if f < 0.55 { low.mix(mid, f / 0.55) } else { mid.mix(high, (f - 0.55) / 0.45) }
    }

    /// El destello del clímax, en pocos escalones (cada cambio de brillo cuesta redibujar).
    fn shine(&self) -> f32 {
        (self.flash * 3.0).ceil() / 3.0 * 0.25
    }

    /// Valor del osciloscopio en `u` (0..1), interpolado entre los puntos.
    fn wave_at(&self, u: f32) -> f32 {
        let p = u.clamp(0.0, 1.0) * (WAVE_POINTS - 1) as f32;
        let i = (p.floor() as usize).min(WAVE_POINTS - 2);
        let t = p - i as f32;
        let t = t * t * (3.0 - 2.0 * t);
        self.wave[i] * (1.0 - t) + self.wave[i + 1] * t
    }

    /// Modo barras: segmentos, tapitas, reflejo y el osciloscopio arriba.
    fn draw_bars(&self, canvas: &mut Canvas, pal: &Palette) {
        let (w, ph) = (canvas.w as f32, canvas.px_h() as f32);
        let floor = ((ph * 0.74 / 2.0).round() * 2.0).min(ph - 2.0);
        let top = (ph * 0.32).round();
        let max_h = (floor - top).max(4.0);
        let seg = if max_h >= 36.0 { 4.0 } else { 2.0 };
        let segments = (max_h / seg).floor().max(1.0) as usize;
        // Todas las barras del mismo ancho (en píxeles enteros), centradas.
        let slot = ((w - 2.0 * (w / 24.0).round().max(1.0)) / SPECTRUM_BANDS as f32).floor().max(1.0);
        let margin = ((w - slot * SPECTRUM_BANDS as f32) / 2.0).floor().max(0.0);
        let gap = if slot >= 3.0 { 1.0 } else { 0.0 };
        let shine = self.shine();
        let sky_top = pal.bg_top.scale(0.30);
        let sky_low = pal.bg_bottom.scale(0.42).mix(pal.petal, 0.06);
        let ground = pal.bg_bottom.scale(0.16);
        canvas.clear(|_, y| {
            let fy = y as f32;
            if fy >= floor {
                let d = (fy - floor) / (ph - floor).max(1.0);
                return ground.mix(Rgb::BLACK, d * 0.6);
            }
            let v = (fy / floor).clamp(0.0, 1.0);
            sky_top.mix(sky_low, v * v)
        });
        // La línea del piso.
        let line = pal.petal.mix(Rgb::WHITE, 0.3 + shine);
        for x in 0..canvas.w as i32 {
            canvas.blend(x, floor as i32, line, 0.55);
        }
        let reflect = (ph - floor - 1.0).max(0.0);
        for (i, (&value, &peak)) in self.bars.iter().zip(&self.peaks).enumerate() {
            let x0 = (margin + i as f32 * slot).round() as i32;
            let x1 = ((margin + (i + 1) as f32 * slot).round() - gap).max(x0 as f32 + 1.0) as i32;
            let lit = (value * segments as f32).round() as usize;
            let cap = ((peak * segments as f32).round() as usize).min(segments - 1);
            for k in 0..segments {
                let f = k as f32 / segments.saturating_sub(1).max(1) as f32;
                let color = Self::heat(f, pal);
                let (alpha, c) = if k < lit {
                    (1.0, color.mix(Rgb::WHITE, shine))
                } else if k == cap && peak > 0.02 {
                    (1.0, pal.petal_light.mix(Rgb::WHITE, 0.65))
                } else {
                    // Las luces apagadas se ven apenas, como en un equipo de verdad.
                    (0.10, color)
                };
                let y_bottom = floor - 1.0 - k as f32 * seg;
                let rows = if seg >= 4.0 { 3 } else { 1 };
                for r in 0..rows {
                    let y = (y_bottom - r as f32) as i32;
                    for x in x0..x1 {
                        canvas.blend(x, y, c, alpha);
                    }
                    // El reflejo: más tenue mientras más lejos del piso.
                    let ry = floor + 1.0 + k as f32 * seg + r as f32;
                    let d = ry - floor;
                    if alpha >= 1.0 && d < reflect {
                        let fade = 0.32 * (1.0 - d / reflect.max(1.0)).powi(2);
                        for x in x0..x1 {
                            canvas.blend(x, ry as i32, c, fade);
                        }
                    }
                }
            }
        }
        self.draw_scope_line(canvas, pal, margin, w - margin, top * 0.5, top * 0.36);
    }

    /// El osciloscopio en línea, en puntos Braille (más finos que los píxeles).
    fn draw_scope_line(&self, canvas: &mut Canvas, pal: &Palette, x0: f32, x1: f32, cy: f32, amp: f32) {
        let color = pal.accent.mix(Rgb::WHITE, 0.35);
        let halo = pal.accent.mix(pal.petal, 0.3);
        // Coordenadas en puntos: dos por píxel a lo ancho, dos por píxel a lo alto.
        let (d0, d1) = (x0 * 2.0, x1 * 2.0);
        let steps = (d1 - d0).max(2.0) as usize;
        let point = |s: usize| {
            let u = s as f32 / steps as f32;
            // Los extremos se apagan a cero: la línea entra y sale del centro.
            let taper = smoothstep(0.0, 0.06, u) * smoothstep(1.0, 0.94, u);
            (d0 + u * (d1 - d0), (cy - self.wave_at(u) * amp * taper) * 2.0)
        };
        let mut last = point(0);
        for s in 1..=steps {
            let next = point(s);
            canvas.line(last.0, last.1, next.0, next.1, color);
            // Un resplandor suave en los píxeles bajo la línea.
            canvas.blend((next.0 / 2.0) as i32, (next.1 / 2.0) as i32, halo, 0.10);
            last = next;
        }
    }

    /// Modo radial: barras alrededor de un círculo que late, y el osciloscopio en anillo.
    fn draw_radial(&self, canvas: &mut Canvas, pal: &Palette) {
        let (w, ph) = (canvas.w as f32, canvas.px_h() as f32);
        let (cx, cy) = (w / 2.0, ph / 2.0);
        // Cabe a lo ancho; a lo alto puede pasarse un poco, solo cuando las barras llegan al tope.
        let big = w.min(ph * 1.15) * 0.5 / 0.92;
        let beat = (self.pulse * 3.0).ceil() / 3.0;
        let r0 = big * 0.34 * (1.0 + 0.05 * beat);
        let len = big * 0.56;
        // Con poco espacio al pie de los rayos, las bandas se juntan de a dos.
        let spokes_per_side = if TAU * r0 / (2 * SPECTRUM_BANDS) as f32 >= 3.0 { SPECTRUM_BANDS } else { SPECTRUM_BANDS / 2 };
        let spokes = spokes_per_side * 2;
        // Barras casi parejas, que se abren apenas hacia afuera: el ancho se decide al pie.
        let half = (TAU * r0 / spokes as f32 * 0.42).clamp(0.7, 2.6);
        let shine = self.shine();
        let back_in = pal.bg_bottom.scale(0.40).mix(pal.petal, 0.05);
        let back_out = pal.bg_top.scale(0.18);
        let ring = pal.petal.mix(Rgb::WHITE, 0.25 + shine + 0.15 * beat);
        let grid = back_in.mix(pal.petal, 0.08);
        // Valor de cada rayo: con pocos rayos, las bandas se juntan de a dos.
        let band = |s: usize| -> (f32, f32) {
            let side = if s < spokes_per_side { s } else { spokes - 1 - s };
            if spokes_per_side == SPECTRUM_BANDS {
                (self.bars[side], self.peaks[side])
            } else {
                let (a, b) = (side * 2, side * 2 + 1);
                (self.bars[a].max(self.bars[b]), self.peaks[a].max(self.peaks[b]))
            }
        };
        canvas.clear(|x, y| {
            let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
            let r = (dx * dx + dy * dy).sqrt();
            let v = (r / (big * 1.3)).min(1.0);
            let mut c = back_in.mix(back_out, v.sqrt());
            // Anillos tenues de referencia.
            let rr = r - r0;
            if rr > 0.0 && rr < len && ((rr - len * 0.5).abs() < 0.5 || (rr - len).abs() < 0.5) {
                c = grid;
            }
            if r < r0 - 1.5 {
                c = pal.bg_top.scale(0.22).mix(pal.bg_bottom.scale(0.3), (r / r0).powi(2));
            } else if r < r0 {
                c = ring;
            }
            if rr < 0.0 || rr > len + 1.0 {
                return c;
            }
            // Ángulo desde arriba, en el sentido del reloj.
            let theta = dx.atan2(-dy).rem_euclid(TAU);
            let slot = theta / TAU * spokes as f32;
            let s = (slot.floor() as usize).min(spokes - 1);
            // Distancia al eje del rayo, en píxeles; bordes suaves.
            let across = TAU * r / spokes as f32;
            let off = (slot.fract() - 0.5).abs() * across;
            let f = rr / len;
            let cover = (half * (0.9 + 0.5 * f) - off + 0.5).clamp(0.0, 1.0);
            if cover <= 0.0 || rr < 1.0 {
                return c;
            }
            let (value, peak) = band(s);
            // El largo va en escalones de medio píxel: menos parpadeo en la terminal.
            let reach = (value * len * 2.0).round() / 2.0;
            let cap = (peak * len).max(1.5).min(len);
            let color = Self::heat(f, pal);
            if rr < reach {
                c.mix(color.mix(Rgb::WHITE, shine), cover)
            } else if (rr - cap - 0.5).abs() < 0.9 && peak > 0.02 {
                c.mix(pal.petal_light.mix(Rgb::WHITE, 0.65), cover)
            } else {
                c.mix(color, 0.04 * cover)
            }
        });
        // El osciloscopio enrollado: un anillo que se deforma con la onda.
        let color = pal.accent.mix(Rgb::WHITE, 0.35);
        let rc = r0 * 0.62;
        let amp = r0 * 0.30;
        let steps = ((TAU * rc * 2.0) as usize).max(24);
        let point = |s: usize| {
            let u = s as f32 / steps as f32;
            let theta = u * TAU;
            // En la unión (arriba) la onda vuelve a cero, para cerrar el anillo.
            let taper = (PI * u).sin().sqrt();
            let r = rc + self.wave_at(u) * amp * taper;
            ((cx + theta.sin() * r) * 2.0, (cy - theta.cos() * r) * 2.0)
        };
        let mut last = point(0);
        for s in 1..=steps {
            let next = point(s);
            canvas.line(last.0, last.1, next.0, next.1, color);
            last = next;
        }
    }
}

impl Scene for Spectrum {
    fn update(&mut self, frame: &Frame, _w: usize, _h: usize) {
        self.advance(frame);
    }

    fn draw(&self, canvas: &mut Canvas, pal: &Palette) {
        if canvas.w < 8 || canvas.px_h() < 8 {
            return;
        }
        let draw_mode = |canvas: &mut Canvas, radial: bool| {
            if radial { self.draw_radial(canvas, pal) } else { self.draw_bars(canvas, pal) }
        };
        draw_mode(canvas, self.radial);
        if self.switch < 1.0 {
            // El modo nuevo se abre en un círculo desde el centro.
            let mut before = Canvas::new(canvas.w, canvas.h);
            draw_mode(&mut before, !self.radial);
            let (w, ph) = (canvas.w as f32, canvas.px_h() as f32);
            let reach = (w * w + ph * ph).sqrt() * 0.5 + 4.0;
            let t = smoothstep(0.0, 1.0, self.switch);
            let radius = t * reach;
            canvas.reveal(&before, |x, y| {
                let d = ((x as f32 + 0.5 - w / 2.0).powi(2) + (y as f32 + 0.5 - ph / 2.0).powi(2)).sqrt();
                ((radius - d) / 4.0 + 0.5).clamp(0.0, 1.0)
            });
        }
    }

    fn new_track(&mut self) {
        self.peaks = [0.0; SPECTRUM_BANDS];
        self.scenery.fade();
    }

    /// Un click cambia de modo: barras o radial.
    fn poke(&mut self, _x: f32, _y: f32) {
        if self.switch >= 1.0 {
            self.toggle();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::Bands;

    fn run(s: &mut Spectrum, bands: &Bands, seconds: f32) {
        for _ in 0..(seconds * 60.0) as usize {
            s.update(&Frame { dt: 1.0 / 60.0, bands, progress: Some(0.5), song_len: 180.0, playing: true }, 120, 34);
        }
    }

    #[test]
    fn peaks_hold_then_fall_onto_the_bars() {
        let mut s = Spectrum::new(1);
        let mut loud = Bands::default();
        loud.spectrum[3] = 0.9;
        run(&mut s, &loud, 0.2);
        assert!((s.peaks[3] - 0.9).abs() < 1e-4);
        // Se apaga: la barra cae primero, la tapita se queda un momento y después cae.
        run(&mut s, &Bands::default(), 0.3);
        assert!(s.bars[3] < 0.3, "{}", s.bars[3]);
        assert!((s.peaks[3] - 0.9).abs() < 1e-4, "{}", s.peaks[3]);
        run(&mut s, &Bands::default(), 1.5);
        assert!(s.peaks[3] < 0.05, "{}", s.peaks[3]);
        assert!(s.peaks.iter().zip(&s.bars).all(|(p, b)| p >= b));
    }

    #[test]
    fn sections_and_clicks_switch_modes_but_not_too_often() {
        let mut s = Spectrum::new(1);
        let start = s.radial;
        run(&mut s, &Bands { section: true, ..Bands::default() }, 1.0 / 60.0);
        assert_eq!(s.radial, start, "recién empezando no cambia");
        run(&mut s, &Bands::default(), MIN_BETWEEN + 1.0);
        run(&mut s, &Bands { section: true, ..Bands::default() }, 1.0 / 60.0);
        assert_ne!(s.radial, start);
        s.poke(0.5, 0.5);
        assert!(s.switch < 1.0);
        let mid = s.radial;
        s.poke(0.5, 0.5);
        assert_eq!(s.radial, mid, "un click a medio cambio no hace nada");
        run(&mut s, &Bands::default(), SWITCH + 0.1);
        assert_eq!(s.switch, 1.0);
    }

    #[test]
    fn bars_rise_with_their_band_in_both_modes() {
        let pal = Palette::default();
        for radial in [false, true] {
            let mut s = Spectrum::new(1);
            s.radial = radial;
            let mut quiet = Canvas::new(120, 40);
            s.draw(&mut quiet, &pal);
            let bands = Bands { spectrum: [0.8; SPECTRUM_BANDS], ..Bands::default() };
            run(&mut s, &bands, 0.5);
            let mut loud = Canvas::new(120, 40);
            s.draw(&mut loud, &pal);
            let light = |c: &Canvas| c.pixels().iter().map(|p| p.0 + p.1 + p.2).sum::<f32>();
            assert!(light(&loud) > light(&quiet) * 1.3, "radial {radial}: {} vs {}", light(&loud), light(&quiet));
        }
    }

    #[test]
    fn draws_at_any_size_and_mid_switch() {
        let pal = Palette::default();
        let mut s = Spectrum::new(4);
        let mut bands = Bands { kick: true, climax: true, section: true, ..Bands::default() };
        for (i, v) in bands.spectrum.iter_mut().enumerate() {
            *v = i as f32 / SPECTRUM_BANDS as f32;
        }
        for (i, v) in bands.wave.iter_mut().enumerate() {
            *v = (i as f32 * 0.5).sin();
        }
        run(&mut s, &bands, 0.3);
        for (w, h) in [(1, 1), (8, 4), (20, 6), (60, 20), (240, 70)] {
            let mut canvas = Canvas::new(w, h);
            s.draw(&mut canvas, &pal);
            s.poke(0.5, 0.5);
            run(&mut s, &bands, 0.2);
            s.draw(&mut canvas, &pal);
        }
    }
}

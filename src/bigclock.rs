//! Reloj grande (tecla `o`): la hora en dígitos de píxeles, al centro de la escena.
//!
//! Para dejar DiskTUI de fondo en el escritorio como reloj. También aparece solo cuando la
//! música lleva un rato en pausa, y se va cuando vuelve. Los dígitos son caracteres de la
//! fuente 8×8 agrandados a bloques, en negrita (cada trazo un píxel más ancho), con una
//! sombra para leerlos sobre cualquier escena. Los dos puntos parpadean cada segundo.

use crate::canvas::Canvas;
use crate::color::Rgb;
use crate::palette::Palette;
use crate::text::glyph;

/// Segundos de pausa antes de que el reloj aparezca solo.
pub const AFTER_PAUSE: f32 = 45.0;

/// "21:07", o "21 07" en el medio segundo en que los dos puntos se apagan.
pub fn text(hours: u32, minutes: u32, colon: bool) -> String {
    format!("{hours:02}{}{minutes:02}", if colon { ':' } else { ' ' })
}

/// Tamaño de cada píxel de la letra: lo más grande que quepa en ~70 % del ancho y ~40 %
/// del alto. `None` si ni a tamaño mínimo cabe.
fn scale(w: usize, h: usize, chars: usize) -> Option<usize> {
    let by_width = (w * 7 / 10) / (chars * 8).max(1);
    let by_height = (h * 4 / 10) / 8;
    let k = by_width.min(by_height);
    (k >= 1).then_some(k)
}

/// Dibuja la hora. Devuelve la fila (en celdas) justo debajo, para escribir la fecha.
pub fn draw(canvas: &mut Canvas, text: &str, pal: &Palette) -> Option<u16> {
    let (w, h) = (canvas.w, canvas.px_h());
    let chars = text.chars().count();
    let k = scale(w, h, chars)?;
    let (glyph_w, glyph_h) = (8 * k, 8 * k);
    let x0 = (w.saturating_sub(chars * glyph_w)) / 2;
    // Un poco por arriba del centro: debajo va la fecha.
    let top = (h.saturating_sub(glyph_h)) * 2 / 5;
    canvas.shade(top.saturating_sub(k * 2 + 2), (top + glyph_h + k * 2 + 6).min(h), 0.6);
    let ink = pal.petal_light.mix(Rgb::WHITE, 0.78);
    let shadow = pal.bg_top.scale(0.25);
    let bold = usize::from(k >= 2);
    for (i, c) in text.chars().enumerate() {
        let rows = glyph(c);
        let gx0 = x0 + i * glyph_w;
        for (gy, row) in rows.iter().enumerate() {
            for gx in 0..8 {
                if row >> gx & 1 == 0 {
                    continue;
                }
                // El bloque de este bit, más un píxel a la derecha (negrita) y su sombra.
                for dy in 0..k {
                    for dx in 0..k + bold {
                        let (x, y) = ((gx0 + gx * k + dx) as i32, (top + gy * k + dy) as i32);
                        let off = k.div_ceil(2) as i32;
                        canvas.paint(x + off, y + off, shadow, 0.8);
                    }
                }
            }
        }
        for (gy, row) in rows.iter().enumerate() {
            for gx in 0..8 {
                if row >> gx & 1 == 0 {
                    continue;
                }
                for dy in 0..k {
                    for dx in 0..k + bold {
                        canvas.solid((gx0 + gx * k + dx) as i32, (top + gy * k + dy) as i32, ink);
                    }
                }
            }
        }
    }
    let below = (top + glyph_h + k * 2 + 2) / 2;
    (below < canvas.h).then_some(below as u16)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_the_time_with_a_blinking_colon() {
        assert_eq!(text(9, 5, true), "09:05");
        assert_eq!(text(21, 47, false), "21 47");
    }

    #[test]
    fn grows_with_the_terminal_and_skips_tiny_ones() {
        assert_eq!(scale(10, 10, 5), None);
        let small = scale(80, 48, 5).unwrap();
        let big = scale(220, 120, 5).unwrap();
        assert!(big > small, "{small} {big}");
        // Nunca más ancho que el 70 % de la pantalla.
        assert!(5 * 8 * big <= 220 * 7 / 10);
    }

    #[test]
    fn draws_the_digits_in_the_middle() {
        let mut canvas = Canvas::new(120, 40);
        canvas.clear(|_, _| Rgb(0.1, 0.1, 0.1));
        let below = draw(&mut canvas, "12:34", &Palette::default()).expect("cabe");
        assert!(below > 20 && below < 40, "{below}");
        // Hay tinta clara en el centro y nada en las orillas.
        let light = |x0: usize, x1: usize| (x0..x1).flat_map(|x| (0..80usize).map(move |y| (x, y))).filter(|&(x, y)| canvas.pixel(x as i32, y as i32).is_some_and(|p| p.0 > 0.7)).count();
        assert!(light(30, 90) > 100);
        assert_eq!(light(0, 10), 0);
    }

    #[test]
    fn does_not_panic_at_odd_sizes() {
        for (w, h) in [(1, 1), (8, 4), (41, 9), (300, 100)] {
            let mut canvas = Canvas::new(w, h);
            draw(&mut canvas, "00:00", &Palette::default());
        }
    }
}

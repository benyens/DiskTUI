//! Filtros de imagen para cualquier escena (tecla `i`): se aplican al lienzo ya dibujado,
//! antes de los textos (karaoke, reloj) para que esos se lean nítidos. Las postales y los
//! GIF salen con el filtro, como se ve en pantalla.
//!
//! - **CRT**: pantalla de tubo: curvatura, líneas de barrido y bordes oscuros.
//! - **película**: sepia, grano fijo, rayas y motas que cambian unas veces por segundo.
//! - **sueño**: lo brillante se desborda en un halo suave, colores pastel.
//! - **noir**: blanco y negro con mucho contraste.
//! - **retro**: solo 16 colores, como una consola de 8 bits, con tramado ordenado.
//! - **ASCII**: la escena hecha de caracteres a color, más tinta donde hay más luz.
//! - **Matrix**: lluvia verde de caracteres; la escena se ve a través de la lluvia.
//!
//! Los dos de texto no cambian los píxeles: le dicen al lienzo que muestre cada celda como
//! un carácter (ver [`TextMode`]). Las postales y los GIF salen igual, con la fuente 8×8.
//!
//! Ninguno parpadea cuadro a cuadro: un cambio de brillo en toda la pantalla obliga a la
//! terminal a redibujarla entera, así que el grano es fijo y lo que se mueve es poco.

use crate::canvas::{Canvas, TextMode};
use crate::color::Rgb;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Filter {
    None,
    Crt,
    Film,
    Dream,
    Noir,
    Retro,
    Ascii,
    Matrix,
}

impl Filter {
    pub const ALL: [Filter; 8] = [Filter::None, Filter::Crt, Filter::Film, Filter::Dream, Filter::Noir, Filter::Retro, Filter::Ascii, Filter::Matrix];

    pub fn parse(name: &str) -> Option<Filter> {
        match name.to_lowercase().as_str() {
            "ninguno" | "no" | "sin" | "none" => Some(Filter::None),
            "crt" | "tubo" | "tele" => Some(Filter::Crt),
            "pelicula" | "película" | "film" | "cine" => Some(Filter::Film),
            "sueno" | "sueño" | "dream" => Some(Filter::Dream),
            "noir" | "byn" | "blanco y negro" => Some(Filter::Noir),
            "retro" | "consola" | "8bit" | "8-bit" => Some(Filter::Retro),
            "ascii" | "texto" | "letras" => Some(Filter::Ascii),
            "matrix" | "matriz" | "lluvia verde" => Some(Filter::Matrix),
            _ => None,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Filter::None => "ninguno",
            Filter::Crt => "crt",
            Filter::Film => "pelicula",
            Filter::Dream => "sueno",
            Filter::Noir => "noir",
            Filter::Retro => "retro",
            Filter::Ascii => "ascii",
            Filter::Matrix => "matrix",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Filter::None => "ninguno",
            Filter::Crt => "CRT",
            Filter::Film => "película antigua",
            Filter::Dream => "sueño",
            Filter::Noir => "noir",
            Filter::Retro => "retro (16 colores)",
            Filter::Ascii => "ASCII",
            Filter::Matrix => "Matrix",
        }
    }

    pub fn step(self, step: i32) -> Filter {
        let i = Self::ALL.iter().position(|f| *f == self).unwrap_or(0) as i32;
        Self::ALL[(i + step).rem_euclid(Self::ALL.len() as i32) as usize]
    }

    /// Aplica el filtro al lienzo. `time` en segundos, para lo poco que se mueve.
    pub fn apply(self, canvas: &mut Canvas, time: f32) {
        canvas.set_text(match self {
            Filter::Ascii => TextMode::Ascii,
            Filter::Matrix => TextMode::Matrix(time),
            _ => TextMode::Off,
        });
        let (w, h) = (canvas.w, canvas.px_h());
        if w == 0 || h == 0 {
            return;
        }
        match self {
            Filter::None | Filter::Ascii | Filter::Matrix => {}
            Filter::Crt => crt(canvas, w, h),
            Filter::Film => film(canvas, w, h, time),
            Filter::Dream => dream(canvas, w, h),
            Filter::Noir => canvas.map_colors(|x, y, c| noir(c).scale(vignette(x, y, w, h, 0.45))),
            Filter::Retro => canvas.map_colors(retro),
        }
    }
}

fn hash(a: u32, b: u32) -> f32 {
    let mut h = a.wrapping_mul(0x9E37_79B1).wrapping_add(b.wrapping_mul(0x85EB_CA77)).wrapping_add(0x68E3_1DA4);
    h ^= h >> 16;
    h = h.wrapping_mul(0x85EB_CA6B);
    h ^= h >> 13;
    h = h.wrapping_mul(0xC2B2_AE35);
    h ^= h >> 16;
    h as f32 / u32::MAX as f32
}

fn luma(c: Rgb) -> f32 {
    0.299 * c.0 + 0.587 * c.1 + 0.114 * c.2
}

/// Bordes oscuros: 1 al centro, `1 - strength` en las esquinas.
fn vignette(x: usize, y: usize, w: usize, h: usize, strength: f32) -> f32 {
    let u = (x as f32 + 0.5) / w as f32 * 2.0 - 1.0;
    let v = (y as f32 + 0.5) / h as f32 * 2.0 - 1.0;
    let r2 = (u * u + v * v) / 2.0;
    1.0 - strength * r2 * r2.sqrt()
}

/// Pantalla de tubo: la imagen se curva hacia afuera (las esquinas quedan negras), cada
/// segunda fila de píxeles más oscura y los bordes apagados.
fn crt(canvas: &mut Canvas, w: usize, h: usize) {
    let bend = 0.045;
    // Primero la curvatura, solo en los píxeles: cada uno toma el color de un punto algo más
    // hacia el centro, así la imagen se abomba y los bordes se curvan.
    let src = canvas.pixels().to_vec();
    for (i, p) in canvas.pixels_mut().iter_mut().enumerate() {
        let (x, y) = (i % w, i / w);
        let u = (x as f32 + 0.5) / w as f32 * 2.0 - 1.0;
        let v = (y as f32 + 0.5) / h as f32 * 2.0 - 1.0;
        let squeeze = 1.0 - bend * (2.0 - u * u - v * v) * 0.5;
        let sx = ((u * squeeze + 1.0) / 2.0 * w as f32) as usize;
        let sy = ((v * squeeze + 1.0) / 2.0 * h as f32) as usize;
        *p = src[sy.min(h - 1) * w + sx.min(w - 1)];
    }
    // Después, para todo (puntos y letras incluidos): esquinas redondeadas, líneas de
    // barrido y bordes apagados.
    canvas.map_colors(|x, y, c| {
        let u = (x as f32 + 0.5) / w as f32 * 2.0 - 1.0;
        let v = (y as f32 + 0.5) / h as f32 * 2.0 - 1.0;
        if (u.abs().powi(8) + v.abs().powi(8)).powf(0.125) > 0.985 {
            return Rgb(0.0, 0.0, 0.0);
        }
        let scan = if y % 2 == 1 { 0.70 } else { 1.0 };
        c.scale(1.12 * scan * vignette(x, y, w, h, 0.55)).mix(Rgb(0.6, 1.0, 0.8), 0.03)
    });
}

/// Película antigua: sepia, negros lavados, grano fijo, y algunas rayas y motas que
/// cambian cuatro veces por segundo.
fn film(canvas: &mut Canvas, w: usize, h: usize, time: f32) {
    let tick = (time * 4.0) as u32;
    // Una o dos rayas verticales que saltan de lugar, a veces ninguna.
    let scratches: Vec<usize> = (0..2).filter(|&i| hash(tick, 40 + i) < 0.6).map(|i| (hash(tick, 50 + i) * w as f32) as usize).collect();
    canvas.map_colors(|x, y, c| {
        let l = luma(c);
        let sepia = Rgb(l * 1.07 + 0.06, l * 0.88 + 0.03, l * 0.66);
        let mut out = c.mix(sepia, 0.85).scale(0.88).add(Rgb(0.07, 0.05, 0.03), 1.0);
        out = out.scale(0.94 + 0.12 * hash(x as u32, y as u32 ^ 0xF11A));
        if scratches.contains(&x) && hash(x as u32 ^ tick, y as u32 / 6) < 0.8 {
            out = out.mix(Rgb(0.95, 0.9, 0.8), 0.35);
        }
        // Motas de polvo: puntitos oscuros que aparecen y se van.
        if hash((x as u32) ^ tick.wrapping_mul(977), y as u32) < 0.0012 {
            out = out.scale(0.25);
        }
        out.scale(vignette(x, y, w, h, 0.6))
    });
}

/// Sueño: lo brillante se desborda en un halo suave (un desenfoque de las luces sumado
/// encima), colores pastel y bordes que se aclaran en vez de oscurecerse.
fn dream(canvas: &mut Canvas, w: usize, h: usize) {
    let src = canvas.pixels();
    // Solo las luces, desenfocadas con dos pasadas de promedio (horizontal y vertical).
    let bright: Vec<Rgb> = src.iter().map(|&c| c.scale(((luma(c) - 0.45) / 0.55).clamp(0.0, 1.0))).collect();
    let blur = |data: &[Rgb], horizontal: bool| -> Vec<Rgb> {
        let r = 3i64;
        let mut out = vec![Rgb(0.0, 0.0, 0.0); data.len()];
        for y in 0..h as i64 {
            for x in 0..w as i64 {
                let mut sum = Rgb(0.0, 0.0, 0.0);
                let mut n = 0.0;
                for d in -r..=r {
                    let (sx, sy) = if horizontal { (x + d, y) } else { (x, y + d) };
                    if sx >= 0 && sy >= 0 && (sx as usize) < w && (sy as usize) < h {
                        sum = sum.add(data[sy as usize * w + sx as usize], 1.0);
                        n += 1.0;
                    }
                }
                out[y as usize * w + x as usize] = sum.scale(1.0 / n);
            }
        }
        out
    };
    let halo = blur(&blur(&bright, true), false);
    canvas.map_colors(|x, y, c| {
        let glow = if y < h { halo[y * w + x] } else { Rgb(0.0, 0.0, 0.0) };
        let pastel = c.scale(0.85).add(Rgb(0.10, 0.07, 0.14), 1.0).add(glow, 0.9);
        let edge = 1.0 - vignette(x, y, w, h, 1.0);
        pastel.mix(Rgb(1.0, 0.92, 0.96), 0.22 * edge)
    });
}

/// Blanco y negro con curva en S: negros más negros, blancos más blancos, un tinte frío.
fn noir(c: Rgb) -> Rgb {
    let l = luma(c).clamp(0.0, 1.0);
    let s = l * l * (3.0 - 2.0 * l);
    let s = (s - 0.5) * 1.15 + 0.5;
    Rgb(s * 0.97, s * 0.99, s * 1.03)
}

/// Paleta de 16 colores al estilo de las consolas de fantasía (Sweetie 16): tiene azules,
/// verdes y tonos cálidos para que cielos, pasto y atardeceres caigan en algún color.
const PALETTE: [Rgb; 16] = [
    Rgb(0.102, 0.110, 0.173),
    Rgb(0.365, 0.153, 0.365),
    Rgb(0.694, 0.243, 0.325),
    Rgb(0.937, 0.490, 0.341),
    Rgb(1.000, 0.804, 0.459),
    Rgb(0.655, 0.941, 0.439),
    Rgb(0.220, 0.718, 0.392),
    Rgb(0.145, 0.443, 0.475),
    Rgb(0.161, 0.212, 0.435),
    Rgb(0.231, 0.365, 0.788),
    Rgb(0.255, 0.651, 0.965),
    Rgb(0.451, 0.937, 0.969),
    Rgb(0.957, 0.957, 0.957),
    Rgb(0.580, 0.690, 0.761),
    Rgb(0.337, 0.424, 0.525),
    Rgb(0.200, 0.235, 0.341),
];

/// Matriz de Bayer 4×4: el umbral de cada píxel según su lugar. Mezcla dos colores de la
/// paleta en un patrón fijo para fingir los tonos intermedios.
const BAYER: [[f32; 4]; 4] = [[0.0, 8.0, 2.0, 10.0], [12.0, 4.0, 14.0, 6.0], [3.0, 11.0, 1.0, 9.0], [15.0, 7.0, 13.0, 5.0]];

fn retro(x: usize, y: usize, c: Rgb) -> Rgb {
    let t = (BAYER[y % 4][x % 4] + 0.5) / 16.0 - 0.5;
    let c = Rgb(c.0 + t * 0.10, c.1 + t * 0.10, c.2 + t * 0.10);
    let mut best = PALETTE[0];
    let mut best_d = f32::MAX;
    for p in PALETTE {
        // El ojo nota más las diferencias de verde que de azul.
        let d = 0.30 * (c.0 - p.0).powi(2) + 0.59 * (c.1 - p.1).powi(2) + 0.11 * (c.2 - p.2).powi(2);
        if d < best_d {
            best_d = d;
            best = p;
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gradient() -> Canvas {
        let mut c = Canvas::new(40, 12);
        c.clear(|x, y| Rgb(x as f32 / 40.0, y as f32 / 24.0, 0.5));
        c
    }

    #[test]
    fn names_round_trip_and_step_through_all() {
        for f in Filter::ALL {
            assert_eq!(Filter::parse(f.key()), Some(f));
        }
        assert_eq!(Filter::parse("película"), Some(Filter::Film));
        assert_eq!(Filter::None.step(-1), Filter::Matrix);
        assert_eq!(Filter::Matrix.step(1), Filter::None);
        assert_eq!(Filter::Retro.step(1), Filter::Ascii);
    }

    #[test]
    fn no_filter_changes_nothing() {
        let mut c = gradient();
        let before = c.to_image();
        Filter::None.apply(&mut c, 1.0);
        assert!(c.to_image() == before);
    }

    #[test]
    fn text_filters_draw_characters_and_switch_back() {
        use ratatui::buffer::Buffer;
        use ratatui::layout::Rect;
        let area = Rect::new(0, 0, 40, 12);
        let render = |c: &Canvas| {
            let mut buf = Buffer::empty(area);
            c.render(&mut buf, area, crate::color::ColorMode::True);
            buf
        };
        let mut c = gradient();
        Filter::Ascii.apply(&mut c, 1.0);
        let buf = render(&c);
        // Más luz, más tinta: a la derecha (más claro) caracteres más densos que a la izquierda.
        let ink = |ch: &str| " .:-=+*#%@".find(ch).unwrap_or(0);
        assert!(ink(buf[(38, 10)].symbol()) > ink(buf[(1, 1)].symbol()), "{} {}", buf[(38, 10)].symbol(), buf[(1, 1)].symbol());
        assert!(buf.content.iter().all(|cell| cell.symbol() != "▀"));
        // La imagen exportada también lleva los caracteres.
        let img = c.to_image();
        assert_eq!(img.get_pixel(0, 0).0, [0, 0, 0]);
        // Matrix: verde, y la lluvia se mueve.
        Filter::Matrix.apply(&mut c, 3.0);
        let a = render(&c);
        Filter::Matrix.apply(&mut c, 3.5);
        let b = render(&c);
        assert!(a.content.iter().zip(&b.content).any(|(x, y)| x != y));
        let greens = a.content.iter().filter(|cell| matches!(cell.fg, ratatui::style::Color::Rgb(r, g, b) if g > r && g > b)).count();
        assert!(greens > 100, "{greens}");
        // Al volver a un filtro normal, vuelven los medios bloques.
        let mut c = gradient();
        Filter::Matrix.apply(&mut c, 1.0);
        Filter::None.apply(&mut c, 1.0);
        assert!(render(&c).content.iter().any(|cell| cell.symbol() == "▀"));
    }

    #[test]
    fn retro_only_uses_the_sixteen_colors() {
        let mut c = gradient();
        Filter::Retro.apply(&mut c, 0.0);
        for &p in c.pixels() {
            assert!(PALETTE.contains(&p), "{p:?}");
        }
    }

    #[test]
    fn noir_is_gray_and_crt_has_dark_corners_and_scanlines() {
        let mut c = gradient();
        Filter::Noir.apply(&mut c, 0.0);
        for &p in c.pixels() {
            assert!((p.0 - p.2).abs() < 0.1, "{p:?}");
        }
        let mut c = Canvas::new(40, 12);
        c.clear(|_, _| Rgb(0.8, 0.8, 0.8));
        Filter::Crt.apply(&mut c, 0.0);
        assert_eq!(c.pixel(0, 0), Some(Rgb(0.0, 0.0, 0.0)));
        let (even, odd) = (c.pixel(20, 10).unwrap(), c.pixel(20, 11).unwrap());
        assert!(odd.0 < even.0 * 0.8, "{even:?} {odd:?}");
    }

    #[test]
    fn dream_spills_light_around_bright_spots_and_film_is_stable() {
        let mut c = Canvas::new(40, 12);
        c.clear(|x, y| if (18..22).contains(&x) && (10..14).contains(&y) { Rgb(1.0, 1.0, 1.0) } else { Rgb(0.05, 0.05, 0.05) });
        let near_before = c.pixel(23, 12).unwrap();
        Filter::Dream.apply(&mut c, 0.0);
        assert!(c.pixel(23, 12).unwrap().0 > near_before.0 + 0.1);
        // El grano no cambia dentro del mismo cuarto de segundo.
        let (mut a, mut b) = (gradient(), gradient());
        Filter::Film.apply(&mut a, 1.01);
        Filter::Film.apply(&mut b, 1.2);
        assert!(a.to_image() == b.to_image());
    }
}

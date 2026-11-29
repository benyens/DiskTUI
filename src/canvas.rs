//! Lienzo de tres capas sobre la grilla de la terminal.
//!
//! 1. Píxeles: 1×2 por celda, dibujados con `▀` (color de frente = píxel superior, fondo =
//!    inferior). Color completo por píxel: fondo, resplandor y pétalos.
//! 2. Braille: 2×4 puntos por celda. Trazo fino de un solo color: tallo, hojas, zarcillos.
//! 3. Glifos: un carácter por celda: polen, chispas, pétalos que caen, tierra.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;

use crate::color::{ColorMode, Rgb};

/// Cómo se muestran las celdas: con medios bloques (lo normal) o con caracteres según el
/// brillo, para los filtros de texto.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum TextMode {
    #[default]
    Off,
    /// Arte ASCII a color: más tinta donde hay más luz.
    Ascii,
    /// Lluvia verde de caracteres sobre la escena. El número es el tiempo, en segundos.
    Matrix(f32),
}

/// De menos a más tinta.
const RAMP: [char; 10] = [' ', '.', ':', '-', '=', '+', '*', '#', '%', '@'];

/// Caracteres de la lluvia: katakana de ancho simple, números y signos. Para las imágenes,
/// la fuente de mapa de bits no tiene katakana: se usan los de `RAIN_IMAGE`.
const RAIN: [char; 24] = ['ﾊ', 'ﾐ', 'ﾋ', 'ｰ', 'ｳ', 'ｼ', 'ﾅ', 'ﾓ', 'ﾆ', 'ｻ', 'ﾜ', 'ﾂ', 'ｵ', 'ﾘ', 'ｱ', 'ﾎ', 'ﾃ', 'ﾏ', '0', '1', '7', 'Z', ':', '='];
const RAIN_IMAGE: [char; 24] = ['H', 'M', 'K', '-', 'U', 'S', 'N', 'W', 'X', 'Y', 'V', 'T', 'O', 'R', 'A', 'F', 'E', 'J', '0', '1', '7', 'Z', ':', '='];

fn hash(a: u32, b: u32) -> f32 {
    let mut h = a.wrapping_mul(0x9E37_79B1).wrapping_add(b.wrapping_mul(0x85EB_CA77)).wrapping_add(0x68E3_1DA4);
    h ^= h >> 16;
    h = h.wrapping_mul(0x85EB_CA6B);
    h ^= h >> 13;
    h = h.wrapping_mul(0xC2B2_AE35);
    h ^= h >> 16;
    h as f32 / u32::MAX as f32
}

#[derive(Clone)]
pub struct Canvas {
    /// Ancho y alto en celdas.
    pub w: usize,
    pub h: usize,
    px: Vec<Rgb>,
    /// Cobertura opaca por píxel (0..1). Si es alta, la celda muestra píxeles y no Braille.
    cover: Vec<f32>,
    dots: Vec<u8>,
    dot_color: Vec<(f32, f32, f32, f32)>,
    glyphs: Vec<Option<(char, Rgb)>>,
    /// Filtros de texto: lo pone el filtro de imagen en cada cuadro.
    text: TextMode,
}

impl Canvas {
    pub fn new(w: usize, h: usize) -> Self {
        let mut c = Canvas {
            w: 0,
            h: 0,
            px: Vec::new(),
            cover: Vec::new(),
            dots: Vec::new(),
            dot_color: Vec::new(),
            glyphs: Vec::new(),
            text: TextMode::Off,
        };
        c.resize(w, h);
        c
    }

    pub fn resize(&mut self, w: usize, h: usize) {
        if w == self.w && h == self.h {
            return;
        }
        self.w = w;
        self.h = h;
        self.px = vec![Rgb::BLACK; w * h * 2];
        self.cover = vec![0.0; w * h * 2];
        self.dots = vec![0; w * h];
        self.dot_color = vec![(0.0, 0.0, 0.0, 0.0); w * h];
        self.glyphs = vec![None; w * h];
    }

    /// Alto de la capa de píxeles.
    pub fn px_h(&self) -> usize {
        self.h * 2
    }

    /// Mostrar las celdas como caracteres (o volver a los medios bloques).
    pub fn set_text(&mut self, mode: TextMode) {
        self.text = mode;
    }

    /// Carácter y color de una celda en modo texto (`None` con el modo apagado).
    /// `image`: para exportar, con caracteres que tenga la fuente de mapa de bits.
    fn text_cell(&self, cx: usize, cy: usize, image: bool) -> Option<(char, Rgb)> {
        let top = self.px[cy * 2 * self.w + cx];
        let bot = self.px[(cy * 2 + 1) * self.w + cx];
        let c = top.mix(bot, 0.5);
        let lum = 0.299 * c.0 + 0.587 * c.1 + 0.114 * c.2;
        // Un poco levantado: los fondos oscuros quedan en puntos, no en vacío.
        let ink = (lum / 0.85).clamp(0.0, 1.0).powf(0.75);
        match self.text {
            TextMode::Off => None,
            TextMode::Ascii => {
                let ch = RAMP[((ink * RAMP.len() as f32) as usize).min(RAMP.len() - 1)];
                // El color de la celda, más vivo: el carácter ya dice cuánta luz hay.
                let top_channel = c.0.max(c.1).max(c.2).max(0.02);
                let vivid = Rgb((c.0 / top_channel).min(1.0), (c.1 / top_channel).min(1.0), (c.2 / top_channel).min(1.0));
                Some((ch, c.mix(vivid, 0.55).scale(0.45 + 0.55 * ink)))
            }
            TextMode::Matrix(time) => {
                let (x, y) = (cx as u32, cy as u32);
                // Una gota por columna, con su velocidad y su cola.
                let speed = 7.0 + 13.0 * hash(x, 1);
                let tail = 5.0 + 13.0 * hash(x, 2);
                let span = self.h as f32 + tail + 6.0 * hash(x, 3);
                let head = ((time * speed + 97.0 * hash(x, 4)) % span).floor();
                let behind = head - cy as f32;
                let rain = if behind == 0.0 {
                    1.0
                } else if behind > 0.0 && behind < tail {
                    // En escalones: la cola se apaga de a octavos.
                    ((1.0 - behind / tail).powf(1.5) * 8.0).round() / 8.0 * 0.75
                } else {
                    0.0
                };
                // Lo oscuro de la escena solo se ve cuando pasa la lluvia; lo claro, siempre.
                let scene = ((ink - 0.2) / 0.55).clamp(0.0, 1.0);
                let light = (scene * 0.85 + rain * 0.6).min(1.0);
                if light < 0.08 {
                    return Some((' ', Rgb::BLACK));
                }
                // Cada carácter cambia cada tanto; la cabeza de la gota, en cada paso.
                let epoch = if behind == 0.0 { head as u32 } else { (time * (0.15 + 0.45 * hash(x ^ 0x55, y))) as u32 };
                let k = (hash(x.wrapping_mul(31) ^ epoch, y) * RAIN.len() as f32) as usize % RAIN.len();
                let ch = if image { RAIN_IMAGE[k] } else { RAIN[k] };
                let color = if behind == 0.0 { Rgb(0.78, 1.0, 0.82) } else { Rgb(0.04 + 0.2 * light * light, 0.18 + 0.82 * light, 0.07 + 0.25 * light * light) };
                Some((ch, color))
            }
        }
    }

    /// Limpia las tres capas y pinta el fondo con `f(x, y)` por píxel.
    pub fn clear(&mut self, f: impl Fn(usize, usize) -> Rgb) {
        for y in 0..self.h * 2 {
            for x in 0..self.w {
                self.px[y * self.w + x] = f(x, y);
            }
        }
        self.cover.iter_mut().for_each(|c| *c = 0.0);
        self.dots.iter_mut().for_each(|d| *d = 0);
        self.dot_color.iter_mut().for_each(|d| *d = (0.0, 0.0, 0.0, 0.0));
        self.glyphs.iter_mut().for_each(|g| *g = None);
    }

    fn px_index(&self, x: i32, y: i32) -> Option<usize> {
        if x < 0 || y < 0 || x as usize >= self.w || y as usize >= self.h * 2 {
            None
        } else {
            Some(y as usize * self.w + x as usize)
        }
    }

    /// Los píxeles, fila por fila (`w` por fila, `h * 2` filas). Para filtros que miran a
    /// los vecinos (desenfoques, distorsiones).
    pub fn pixels(&self) -> &[Rgb] {
        &self.px
    }

    pub fn pixels_mut(&mut self) -> &mut [Rgb] {
        &mut self.px
    }

    /// Pasa cada color del lienzo por `f(x, y, color)`: los píxeles con su posición, y los
    /// puntos Braille y las letras con la del píxel de arriba de su celda.
    pub fn map_colors(&mut self, f: impl Fn(usize, usize, Rgb) -> Rgb) {
        let w = self.w;
        for (i, p) in self.px.iter_mut().enumerate() {
            *p = f(i % w.max(1), i / w.max(1), *p);
        }
        for (i, d) in self.dot_color.iter_mut().enumerate() {
            let n = d.3;
            if n > 0.0 {
                let c = f(i % w.max(1), (i / w.max(1)) * 2, Rgb(d.0 / n, d.1 / n, d.2 / n));
                *d = (c.0 * n, c.1 * n, c.2 * n, n);
            }
        }
        for (i, g) in self.glyphs.iter_mut().enumerate() {
            if let Some((_, c)) = g {
                *c = f(i % w.max(1), (i / w.max(1)) * 2, *c);
            }
        }
    }

    /// Oscurece todo el lienzo: `k` = 1 lo deja igual, 0 lo deja en negro. Para fundidos.
    pub fn dim(&mut self, k: f32) {
        let k = k.clamp(0.0, 1.0);
        for p in &mut self.px {
            *p = p.scale(k);
        }
        for c in &mut self.dot_color {
            *c = (c.0 * k, c.1 * k, c.2 * k, c.3);
        }
        for g in self.glyphs.iter_mut().flatten() {
            g.1 = g.1.scale(k);
        }
    }

    /// Tiñe todo el lienzo hacia `color` en proporción `k` (0..1). Para destellos.
    pub fn wash(&mut self, color: Rgb, k: f32) {
        let k = k.clamp(0.0, 1.0);
        for p in &mut self.px {
            *p = p.mix(color, k);
        }
        for d in &mut self.dot_color {
            let n = d.3;
            *d = (d.0 + (color.0 * n - d.0) * k, d.1 + (color.1 * n - d.1) * k, d.2 + (color.2 * n - d.2) * k, n);
        }
        for g in self.glyphs.iter_mut().flatten() {
            g.1 = g.1.mix(color, k);
        }
    }

    /// Funde `before` (lo que se veía) con este lienzo (lo nuevo): `t` = 0 muestra solo
    /// `before`, 1 solo lo nuevo. Los puntos y glifos de cada lado se disuelven en el fondo
    /// en su mitad del fundido. Si los tamaños no coinciden, no hace nada.
    pub fn crossfade(&mut self, before: &Canvas, t: f32) {
        self.reveal(before, |_, _| t);
    }

    /// Como `crossfade`, pero cada píxel con su propia proporción: `mask(x, y)` = 0 muestra
    /// `before` ahí, 1 lo nuevo. Sirve para cortinas, círculos y barridos.
    pub fn reveal(&mut self, before: &Canvas, mask: impl Fn(usize, usize) -> f32) {
        if before.w != self.w || before.h != self.h {
            return;
        }
        let mut amount = vec![0.0f32; self.px.len()];
        for (i, m) in amount.iter_mut().enumerate() {
            *m = mask(i % self.w.max(1), i / self.w.max(1)).clamp(0.0, 1.0);
            self.px[i] = before.px[i].mix(self.px[i], *m);
            self.cover[i] = before.cover[i] + (self.cover[i] - before.cover[i]) * *m;
        }
        for i in 0..self.w * self.h {
            let (cx, cy) = (i % self.w, i / self.w);
            let t = 0.5 * (amount[cy * 2 * self.w + cx] + amount[(cy * 2 + 1) * self.w + cx]);
            // Primera mitad: queda la capa fina de antes, apagándose; segunda: entra la nueva.
            let (strength, from_before) = if t < 0.5 { (1.0 - 2.0 * t, true) } else { (2.0 * t - 1.0, false) };
            let under = self.px[cy * 2 * self.w + cx].mix(self.px[(cy * 2 + 1) * self.w + cx], 0.5);
            if from_before {
                self.dots[i] = before.dots[i];
                self.dot_color[i] = before.dot_color[i];
                self.glyphs[i] = before.glyphs[i];
            }
            let n = self.dot_color[i].3;
            if n > 0.0 {
                let d = &mut self.dot_color[i];
                let k = 1.0 - strength;
                *d = (d.0 + (under.0 * n - d.0) * k, d.1 + (under.1 * n - d.1) * k, d.2 + (under.2 * n - d.2) * k, n);
            }
            if let Some(g) = &mut self.glyphs[i] {
                g.1 = under.mix(g.1, strength);
            }
        }
    }

    /// Mezcla un color opaco con transparencia `alpha` sobre el píxel.
    pub fn blend(&mut self, x: i32, y: i32, c: Rgb, alpha: f32) {
        if let Some(i) = self.px_index(x, y) {
            self.px[i] = self.px[i].mix(c, alpha);
            self.cover[i] = self.cover[i].max(alpha);
        }
    }

    /// Oscurece una franja horizontal (filas de píxeles `y0..y1`) en proporción `k`, con
    /// los bordes suaves. Para poner texto encima.
    pub fn shade(&mut self, y0: usize, y1: usize, k: f32) {
        let ph = self.h * 2;
        let (y0, y1) = (y0.min(ph), y1.min(ph));
        let span = (y1.saturating_sub(y0)).max(1) as f32;
        for y in y0..y1 {
            let v = (y - y0) as f32 / span;
            // Más oscuro al centro, desvanecido hacia los bordes.
            let edge = (v * 4.0).min((1.0 - v) * 4.0).min(1.0);
            let dark = 1.0 - k.clamp(0.0, 1.0) * edge;
            for x in 0..self.w {
                let i = y * self.w + x;
                self.px[i] = self.px[i].scale(dark);
            }
        }
    }

    /// Color del píxel, o `None` fuera del lienzo.
    pub fn pixel(&self, x: i32, y: i32) -> Option<Rgb> {
        self.px_index(x, y).map(|i| self.px[i])
    }

    /// Pinta el píxel opaco y tapa lo fino de su celda (puntos y glifos): para marcos que
    /// van delante de todo.
    pub fn solid(&mut self, x: i32, y: i32, c: Rgb) {
        if let Some(i) = self.px_index(x, y) {
            self.px[i] = c;
            self.cover[i] = 1.0;
            let cell = (y as usize / 2) * self.w + x as usize;
            self.glyphs[cell] = None;
            self.dots[cell] = 0;
        }
    }

    /// Pinta el píxel con transparencia, como parte del fondo: no cuenta como cobertura
    /// opaca, así que el trazo Braille se sigue viendo encima (cerros, luna).
    pub fn paint(&mut self, x: i32, y: i32, c: Rgb, alpha: f32) {
        if let Some(i) = self.px_index(x, y) {
            self.px[i] = self.px[i].mix(c, alpha);
        }
    }

    /// Suma luz al píxel (resplandor). No cuenta como cobertura opaca.
    pub fn glow(&mut self, x: i32, y: i32, c: Rgb, k: f32) {
        if let Some(i) = self.px_index(x, y) {
            self.px[i] = self.px[i].add(c, k);
        }
    }

    /// Enciende un punto Braille. Coordenadas en puntos: 2 por celda en x, 4 en y.
    pub fn dot(&mut self, x: i32, y: i32, c: Rgb) {
        if x < 0 || y < 0 || x as usize >= self.w * 2 || y as usize >= self.h * 4 {
            return;
        }
        let (cx, cy) = (x as usize / 2, y as usize / 4);
        const BITS: [[u8; 2]; 4] = [[0x01, 0x08], [0x02, 0x10], [0x04, 0x20], [0x40, 0x80]];
        let i = cy * self.w + cx;
        self.dots[i] |= BITS[y as usize % 4][x as usize % 2];
        let d = &mut self.dot_color[i];
        *d = (d.0 + c.0, d.1 + c.1, d.2 + c.2, d.3 + 1.0);
    }

    /// Punto Braille translúcido: `alpha` lo funde con lo que haya detrás en la capa de
    /// píxeles (resplandor, nebulosa), para que un trazo tenue no se vea oscuro sobre luz.
    pub fn dot_over(&mut self, x: i32, y: i32, c: Rgb, alpha: f32) {
        if x < 0 || y < 0 || x as usize >= self.w * 2 || y as usize >= self.h * 4 {
            return;
        }
        let behind = self.cell_bg(x as usize / 2, y as usize / 4);
        self.dot(x, y, behind.mix(c, alpha));
    }

    /// Línea Braille entre dos puntos (coordenadas en puntos, con decimales).
    pub fn line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, c: Rgb) {
        let steps = (x1 - x0).abs().max((y1 - y0).abs()).ceil().max(1.0) as i32;
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            self.dot(
                (x0 + (x1 - x0) * t).round() as i32,
                (y0 + (y1 - y0) * t).round() as i32,
                c,
            );
        }
    }

    /// Color medio del fondo de una celda (sus dos píxeles).
    fn cell_bg(&self, cx: usize, cy: usize) -> Rgb {
        let top = self.px[cy * 2 * self.w + cx];
        let bot = self.px[(cy * 2 + 1) * self.w + cx];
        top.mix(bot, 0.5)
    }

    /// Coloca un glifo en una celda. `alpha` lo funde con el fondo.
    pub fn glyph(&mut self, cx: i32, cy: i32, ch: char, c: Rgb, alpha: f32) {
        if cx < 0 || cy < 0 || cx as usize >= self.w || cy as usize >= self.h {
            return;
        }
        let (cx, cy) = (cx as usize, cy as usize);
        let color = self.cell_bg(cx, cy).mix(c, alpha);
        self.glyphs[cy * self.w + cx] = Some((ch, color));
    }

    /// ¿La celda tiene píxeles opacos (flor, sol, planeta)?
    pub fn covered(&self, cx: i32, cy: i32) -> bool {
        if cx < 0 || cy < 0 || cx as usize >= self.w || cy as usize >= self.h {
            return false;
        }
        let (cx, cy) = (cx as usize, cy as usize);
        self.cover[cy * 2 * self.w + cx].max(self.cover[(cy * 2 + 1) * self.w + cx]) > 0.3
    }

    /// ¿La celda ya tiene algo dibujado encima del fondo (píxeles opacos, trazo o glifo)?
    pub fn occupied(&self, cx: i32, cy: i32) -> bool {
        if cx < 0 || cy < 0 || cx as usize >= self.w || cy as usize >= self.h {
            return true;
        }
        let i = cy as usize * self.w + cx as usize;
        self.covered(cx, cy) || self.dots[i] != 0 || self.glyphs[i].is_some()
    }

    /// Convierte el lienzo en una imagen, para la postal. Cada celda mide 8×16 píxeles.
    /// Los píxeles y el Braille salen exactos; los glifos, que son texto, se aproximan con
    /// puntos y bloques.
    pub fn to_image(&self) -> image::RgbImage {
        const CW: u32 = 8;
        const CH: u32 = 16;
        let mut img = image::RgbImage::new(self.w as u32 * CW, self.h as u32 * CH);
        let rgb = |c: Rgb| {
            let (r, g, b) = c.to_u8();
            image::Rgb([r, g, b])
        };
        let fill = |img: &mut image::RgbImage, x0: u32, y0: u32, w: u32, h: u32, c: Rgb| {
            for y in y0..(y0 + h).min(img.height()) {
                for x in x0..(x0 + w).min(img.width()) {
                    img.put_pixel(x, y, rgb(c));
                }
            }
        };
        for cy in 0..self.h {
            for cx in 0..self.w {
                let i = cy * self.w + cx;
                let (x0, y0) = (cx as u32 * CW, cy as u32 * CH);
                let top = self.px[cy * 2 * self.w + cx];
                let bot = self.px[(cy * 2 + 1) * self.w + cx];
                let solid = self.cover[cy * 2 * self.w + cx].max(self.cover[(cy * 2 + 1) * self.w + cx]);
                if self.glyphs[i].is_none()
                    && (self.dots[i] == 0 || solid >= 0.5)
                    && let Some((ch, color)) = self.text_cell(cx, cy, true)
                {
                    // Modo texto: el carácter de la fuente 8×8, estirado al doble de alto.
                    fill(&mut img, x0, y0, CW, CH, Rgb::BLACK);
                    for (row, bits) in crate::text::glyph(ch).iter().enumerate() {
                        for col in 0..8 {
                            if bits >> col & 1 != 0 {
                                fill(&mut img, x0 + col, y0 + row as u32 * 2, 1, 2, color);
                            }
                        }
                    }
                    continue;
                }
                let (top, bot) = if self.text == TextMode::Off { (top, bot) } else { (Rgb::BLACK, Rgb::BLACK) };
                fill(&mut img, x0, y0, CW, CH / 2, top);
                fill(&mut img, x0, y0 + CH / 2, CW, CH / 2, bot);
                if let Some((ch, color)) = self.glyphs[i] {
                    let bg = top.mix(bot, 0.5);
                    match ch {
                        '░' => fill(&mut img, x0, y0, CW, CH, bg.mix(color, 0.25)),
                        '▒' => fill(&mut img, x0, y0, CW, CH, bg.mix(color, 0.5)),
                        '▓' => fill(&mut img, x0, y0, CW, CH, bg.mix(color, 0.75)),
                        '█' => fill(&mut img, x0, y0, CW, CH, color),
                        // Flores y estrellas: una cruz. El resto: un punto.
                        '✿' | '❀' | '❁' | '✾' | '✦' | '✧' | '⁕' => {
                            fill(&mut img, x0 + 3, y0 + 4, 2, 8, color);
                            fill(&mut img, x0 + 1, y0 + 7, 6, 2, color);
                        }
                        '•' => fill(&mut img, x0 + 2, y0 + 6, 4, 4, color),
                        _ => fill(&mut img, x0 + 3, y0 + 7, 2, 2, color),
                    }
                } else if self.dots[i] != 0 && solid < 0.5 {
                    let d = self.dot_color[i];
                    let color = Rgb(d.0 / d.3, d.1 / d.3, d.2 / d.3);
                    const BITS: [[u8; 2]; 4] = [[0x01, 0x08], [0x02, 0x10], [0x04, 0x20], [0x40, 0x80]];
                    for (row, bits) in BITS.iter().enumerate() {
                        for (col, bit) in bits.iter().enumerate() {
                            if self.dots[i] & bit != 0 {
                                fill(&mut img, x0 + col as u32 * 4, y0 + row as u32 * 4, 3, 3, color);
                            }
                        }
                    }
                }
            }
        }
        img
    }

    /// Vuelca el lienzo en el buffer de ratatui.
    pub fn render(&self, buf: &mut Buffer, area: Rect, mode: ColorMode) {
        let w = self.w.min(area.width as usize);
        let h = self.h.min(area.height as usize);
        for cy in 0..h {
            for cx in 0..w {
                let i = cy * self.w + cx;
                let top = self.px[cy * 2 * self.w + cx];
                let bot = self.px[(cy * 2 + 1) * self.w + cx];
                let solid = self.cover[cy * 2 * self.w + cx].max(self.cover[(cy * 2 + 1) * self.w + cx]);
                let cell = &mut buf[(area.x + cx as u16, area.y + cy as u16)];
                // Modo texto: fondo negro; los glifos y el Braille de la escena se quedan.
                let (top, bot) = if self.text == TextMode::Off { (top, bot) } else { (Rgb::BLACK, Rgb::BLACK) };
                if self.glyphs[i].is_none()
                    && (self.dots[i] == 0 || solid >= 0.5)
                    && let Some((ch, color)) = self.text_cell(cx, cy, false)
                {
                    cell.set_char(ch).set_style(Style::new().fg(mode.color(color)).bg(mode.color(Rgb::BLACK)));
                    continue;
                }

                if let Some((ch, color)) = self.glyphs[i] {
                    cell.set_char(ch).set_style(
                        Style::new().fg(mode.color(color)).bg(mode.color(top.mix(bot, 0.5))),
                    );
                } else if self.dots[i] != 0 && solid < 0.5 {
                    let d = self.dot_color[i];
                    let fg = Rgb(d.0 / d.3, d.1 / d.3, d.2 / d.3);
                    let ch = char::from_u32(0x2800 + self.dots[i] as u32).unwrap_or(' ');
                    cell.set_char(ch)
                        .set_style(Style::new().fg(mode.color(fg)).bg(mode.color(top.mix(bot, 0.5))));
                } else {
                    let (ct, cb) = (mode.color(top), mode.color(bot));
                    if ct == cb {
                        cell.set_char(' ').set_style(Style::new().bg(cb));
                    } else {
                        cell.set_char('▀').set_style(Style::new().fg(ct).bg(cb));
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn braille_bits_map_to_unicode() {
        let mut c = Canvas::new(2, 1);
        c.clear(|_, _| Rgb::BLACK);
        c.dot(0, 0, Rgb::WHITE); // arriba-izquierda: bit 1
        c.dot(1, 3, Rgb::WHITE); // abajo-derecha: bit 8
        let mut buf = Buffer::empty(Rect::new(0, 0, 2, 1));
        c.render(&mut buf, Rect::new(0, 0, 2, 1), ColorMode::True);
        assert_eq!(buf[(0, 0)].symbol(), "⢁");
    }

    #[test]
    fn image_export_matches_the_canvas() {
        let mut c = Canvas::new(3, 2);
        c.clear(|_, _| Rgb(0.0, 0.0, 1.0));
        c.blend(0, 0, Rgb(1.0, 0.0, 0.0), 1.0); // píxel superior de la celda (0,0)
        c.dot(2, 0, Rgb(0.0, 1.0, 0.0)); // punto Braille en la celda (1,0)
        let img = c.to_image();
        assert_eq!((img.width(), img.height()), (24, 32));
        assert_eq!(img.get_pixel(3, 3).0, [255, 0, 0]);
        assert_eq!(img.get_pixel(3, 12).0, [0, 0, 255]);
        assert_eq!(img.get_pixel(9, 1).0, [0, 255, 0]);
        assert_eq!(img.get_pixel(11, 3).0, [0, 0, 255], "fuera del punto de 3×3");
        assert_eq!(img.get_pixel(20, 20).0, [0, 0, 255]);
    }

    #[test]
    fn opaque_pixels_hide_braille() {
        let mut c = Canvas::new(1, 1);
        c.clear(|_, _| Rgb::BLACK);
        c.dot(0, 0, Rgb::WHITE);
        c.blend(0, 0, Rgb(1.0, 0.0, 0.0), 1.0);
        let mut buf = Buffer::empty(Rect::new(0, 0, 1, 1));
        c.render(&mut buf, Rect::new(0, 0, 1, 1), ColorMode::True);
        assert_eq!(buf[(0, 0)].symbol(), "▀");
    }

    #[test]
    fn crossfade_goes_from_old_to_new() {
        let mut old = Canvas::new(4, 2);
        old.clear(|_, _| Rgb(1.0, 0.0, 0.0));
        old.dot(0, 0, Rgb::WHITE);
        let mut new = Canvas::new(4, 2);
        new.clear(|_, _| Rgb(0.0, 0.0, 1.0));
        let mut start = new.clone();
        start.crossfade(&old, 0.0);
        assert_eq!(start.px[0], Rgb(1.0, 0.0, 0.0));
        assert_eq!(start.dots[0], old.dots[0], "al empezar se ven los puntos de antes");
        let mut end = new.clone();
        end.crossfade(&old, 1.0);
        assert_eq!(end.px[0], Rgb(0.0, 0.0, 1.0));
        assert_eq!(end.dots[0], 0);
        let mut middle = new.clone();
        middle.crossfade(&old, 0.5);
        assert!((middle.px[0].0 - 0.5).abs() < 1e-5 && (middle.px[0].2 - 0.5).abs() < 1e-5);
        // Tamaños distintos: no toca nada.
        let mut other = Canvas::new(5, 2);
        other.clear(|_, _| Rgb::BLACK);
        other.crossfade(&old, 0.5);
        assert_eq!(other.px[0], Rgb::BLACK);
    }
}

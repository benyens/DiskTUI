//! Ayuda de atajos (tecla `?`): todas las teclas del reproductor a la vista, por grupos,
//! en un panel sobre la escena. `?` o `Esc` lo cierran.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::Span;

use crate::color::{ColorMode, Rgb};
use crate::palette::Palette;

/// Los atajos, por grupo: (tecla, qué hace). Mismo contenido que `--help`, ordenado por uso.
pub const GROUPS: &[(&str, &[(&str, &str)])] = &[
    (
        "Música",
        &[
            ("espacio", "pausa"),
            ("+ / -", "volumen"),
            ("← / →", "retroceder / adelantar 10 s"),
            ("n / p", "canción siguiente / anterior"),
            ("a", "aleatorio"),
            ("r", "repetir"),
            ("f", "favorita ★"),
            ("z", "temporizador para dormir"),
        ],
    ),
    (
        "Escenas",
        &[
            ("e", "cambiar de escena"),
            ("/", "cartelera de escenas, con búsqueda"),
            ("x", "sacar o agregar a tu lista"),
            ("E", "fijar la escena a esta canción"),
            ("i", "filtro de imagen"),
            ("click", "cada escena responde"),
        ],
    ),
    (
        "En pantalla",
        &[
            ("h", "mostrar u ocultar el HUD"),
            ("c", "carátula"),
            ("t", "tarjeta de la canción"),
            ("l", "letras sincronizadas"),
            ("k", "karaoke"),
            ("o", "reloj grande"),
            ("d", "detalles de la canción"),
        ],
    ),
    (
        "Guardar y jugar",
        &[
            ("s", "postal PNG"),
            ("w", "fondo de pantalla 4K"),
            ("g", "GIF de 8 segundos"),
            ("v", "historia vertical (MP4 con sonido)"),
            ("j", "minijuego de ritmo (c calibra)"),
            ("m", "volver al menú"),
            ("q", "salir"),
        ],
    ),
];

/// Dibuja el panel centrado en `area`. Con espacio, los grupos van de a dos por fila.
pub fn draw(buf: &mut Buffer, area: Rect, pal: &Palette, mode: ColorMode) {
    let key_w = GROUPS.iter().flat_map(|(_, keys)| keys.iter()).map(|(k, _)| width(k)).max().unwrap_or(0);
    let text_w = GROUPS.iter().flat_map(|(_, keys)| keys.iter()).map(|(_, t)| width(t)).max().unwrap_or(0);
    let column = key_w + 2 + text_w;
    let two = area.width as usize >= column * 2 + 10;
    let per_row = if two { 2 } else { 1 };
    // Alto: por cada fila de grupos, el título más el grupo más largo de esa fila.
    let rows: usize = GROUPS.chunks(per_row).map(|row| 1 + row.iter().map(|(_, k)| k.len()).max().unwrap_or(0) + 1).sum();
    let panel_w = (column * per_row + 3 * (per_row - 1) + 6).min(area.width as usize) as u16;
    let panel_h = (rows + 3).min(area.height as usize) as u16;
    if panel_w < 20 || panel_h < 6 {
        return;
    }
    let panel = Rect { x: area.x + (area.width - panel_w) / 2, y: area.y + (area.height - panel_h) / 2, width: panel_w, height: panel_h };
    let bg = pal.bg_top.scale(0.45);
    let border = pal.petal.mix(bg, 0.3);
    for y in panel.top()..panel.bottom() {
        for x in panel.left()..panel.right() {
            let edge_x = x == panel.left() || x == panel.right() - 1;
            let edge_y = y == panel.top() || y == panel.bottom() - 1;
            let ch = match (edge_x, edge_y, x == panel.left(), y == panel.top()) {
                (true, true, true, true) => '╭',
                (true, true, false, true) => '╮',
                (true, true, true, false) => '╰',
                (true, true, false, false) => '╯',
                (true, false, _, _) => '│',
                (false, true, _, _) => '─',
                _ => ' ',
            };
            buf[(x, y)].set_char(ch).set_style(Style::new().fg(mode.color(border)).bg(mode.color(bg)));
        }
    }
    let title = " ✿ Atajos   ·   ? o Esc para cerrar ";
    let tx = panel.x + panel.width.saturating_sub(width(title) as u16) / 2;
    put(buf, panel, mode, tx, panel.y, title, pal.petal.mix(Rgb::WHITE, 0.3), true);
    let heading = pal.accent.mix(Rgb::WHITE, 0.35);
    let key_color = pal.petal_light.mix(Rgb::WHITE, 0.5);
    let text_color = bg.mix(Rgb::WHITE, 0.82);
    let mut y = panel.y + 2;
    for row in GROUPS.chunks(per_row) {
        let tallest = row.iter().map(|(_, k)| k.len()).max().unwrap_or(0) as u16;
        for (i, (name, keys)) in row.iter().enumerate() {
            let x = panel.x + 3 + (i * (column + 3)) as u16;
            put(buf, panel, mode, x, y, name, heading, true);
            for (n, (key, what)) in keys.iter().enumerate() {
                let ky = y + 1 + n as u16;
                put(buf, panel, mode, x, ky, key, key_color, true);
                put(buf, panel, mode, x + key_w as u16 + 2, ky, what, text_color, false);
            }
        }
        y += tallest + 2;
    }
}

fn width(text: &str) -> usize {
    Span::raw(text).width()
}

/// Escribe sin salirse del panel (deja libre el borde).
#[allow(clippy::too_many_arguments)]
fn put(buf: &mut Buffer, panel: Rect, mode: ColorMode, x: u16, y: u16, text: &str, fg: Rgb, bold: bool) {
    let mut col = x;
    for ch in text.chars() {
        let w = width(&ch.to_string()).max(1) as u16;
        if col + w >= panel.right() || y + 1 >= panel.bottom() || y <= panel.y && !bold {
            break;
        }
        let cell = &mut buf[(col, y)];
        cell.set_char(ch);
        cell.fg = mode.color(fg);
        if bold {
            cell.modifier.insert(Modifier::BOLD);
        }
        col += w;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_player_key_in_the_help_text_is_in_the_panel() {
        let listed: Vec<&str> = GROUPS.iter().flat_map(|(_, keys)| keys.iter().map(|(k, _)| *k)).collect();
        for key in ["e", "/", "x", "E", "i", "j", "o", "w", "k", "l", "z", "m", "q", "s", "g", "v", "d", "c", "t", "f", "a", "r", "h"] {
            assert!(listed.contains(&key), "falta {key}");
        }
    }

    #[test]
    fn fits_or_steps_aside_at_any_size() {
        let pal = Palette::default();
        for (w, h) in [(10, 5), (40, 20), (80, 30), (120, 40), (220, 60)] {
            let area = Rect::new(0, 0, w, h);
            let mut buf = Buffer::empty(area);
            draw(&mut buf, area, &pal, ColorMode::True);
        }
        // Con espacio, se ven los títulos de los grupos.
        let area = Rect::new(0, 0, 120, 40);
        let mut buf = Buffer::empty(area);
        draw(&mut buf, area, &pal, ColorMode::True);
        let text: String = (0..40).flat_map(|y| (0..120).map(move |x| (x, y))).map(|(x, y)| buf[(x, y)].symbol().to_string()).collect();
        assert!(text.contains("Música") && text.contains("Guardar"));
    }
}

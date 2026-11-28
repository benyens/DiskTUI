//! Cartelera de escenas: para elegir entre tantas como se elige una película.
//!
//! Arriba, la escena elegida en grande y en vivo (con el filtro de imagen puesto). Debajo,
//! su ícono, nombre, de qué se trata y con qué ánimos sale. Abajo, un carrusel de
//! miniaturas, también en vivo, que se corre con las flechas. Escribir busca: por nombre,
//! por descripción o por ánimo ("triste", "lluvia", "neon"). La primera tarjeta es la
//! automática, que muestra lo que está eligiendo la lista.
//!
//! Se abre con `/` mientras suena la música, o con Enter en la fila *Escena* del menú.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::Span;

use crate::canvas::Canvas;
use crate::color::{ColorMode, Rgb};
use crate::filter::Filter;
use crate::palette::Palette;
use crate::playlist::Playlist;
use crate::scene::{SceneChoice, SceneKind};
use crate::stage::Stage;

/// Qué pasó con una tecla.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    /// Nada que hacer afuera (se movió, escribió, borró).
    Stay,
    /// Cerrar sin cambiar nada.
    Close,
    /// Poner esta escena (o la automática).
    Choose(SceneChoice),
}

pub struct Gallery {
    query: String,
    /// Posición dentro de las tarjetas que calzan con la búsqueda.
    cursor: usize,
}

/// Minúsculas y sin tildes: "Callejón" y "callejon" son lo mismo al buscar.
fn fold(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'ä' | 'â' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'ñ' => 'n',
            other => other,
        })
        .collect()
}

/// ¿Calza la tarjeta con lo buscado? Cada palabra tiene que aparecer en algún lado.
fn matches(choice: SceneChoice, query: &str) -> bool {
    let haystack = match choice {
        SceneChoice::Auto => fold("automática auto elige sola según el ánimo lista"),
        SceneChoice::Fixed(kind) => {
            let moods: Vec<&str> = kind.moods().iter().map(|m| m.name()).collect();
            fold(&format!("{} {} {} {}", kind.name(), kind.key(), kind.blurb(), moods.join(" ")))
        }
    };
    fold(query).split_whitespace().all(|word| haystack.contains(word))
}

impl Gallery {
    /// Abre con el cursor en `current` (la escena que se está viendo, o la automática).
    pub fn new(current: SceneChoice) -> Self {
        let mut g = Gallery { query: String::new(), cursor: 0 };
        g.cursor = g.entries().iter().position(|c| *c == current).unwrap_or(0);
        g
    }

    /// Las tarjetas que calzan con la búsqueda: la automática primero, después las escenas.
    pub fn entries(&self) -> Vec<SceneChoice> {
        std::iter::once(SceneChoice::Auto)
            .chain(SceneKind::ALL.into_iter().map(SceneChoice::Fixed))
            .filter(|c| matches(*c, &self.query))
            .collect()
    }

    pub fn selected(&self) -> Option<SceneChoice> {
        self.entries().get(self.cursor).copied()
    }

    #[cfg(test)]
    pub fn query(&self) -> &str {
        &self.query
    }

    pub fn key(&mut self, key: KeyEvent) -> Action {
        let n = self.entries().len();
        match key.code {
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => return Action::Close,
            KeyCode::Esc if !self.query.is_empty() => {
                self.query.clear();
                self.cursor = 0;
            }
            KeyCode::Esc => return Action::Close,
            KeyCode::Enter => return self.selected().map(Action::Choose).unwrap_or(Action::Stay),
            KeyCode::Left | KeyCode::Up if n > 0 => self.cursor = (self.cursor + n - 1) % n,
            KeyCode::Right | KeyCode::Down | KeyCode::Tab if n > 0 => self.cursor = (self.cursor + 1) % n,
            KeyCode::Home => self.cursor = 0,
            KeyCode::End => self.cursor = n.saturating_sub(1),
            KeyCode::Backspace => {
                // Al borrar se queda en la misma tarjeta si sigue en la lista.
                let keep = self.selected();
                self.query.pop();
                self.cursor = keep.and_then(|k| self.entries().iter().position(|c| *c == k)).unwrap_or(0);
            }
            KeyCode::Char(c) if !key.modifiers.intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) => {
                self.query.push(c);
                self.cursor = 0;
            }
            _ => {}
        }
        Action::Stay
    }

    /// Dibuja la cartelera en todo `area`. `auto_scene` es la escena que muestra la tarjeta
    /// automática; `hero` y `thumb` son lienzos de trabajo (se ajustan de tamaño solos).
    #[allow(clippy::too_many_arguments)]
    pub fn draw(&self, buf: &mut Buffer, area: Rect, stage: &Stage, auto_scene: SceneKind, playlist: &Playlist, filter: Filter, time: f32, pal: &Palette, mode: ColorMode, hero: &mut Canvas, thumb: &mut Canvas) {
        let bg = pal.bg_top.scale(0.35);
        for y in area.top()..area.bottom() {
            for x in area.left()..area.right() {
                buf[(x, y)].set_char(' ').set_style(Style::new().bg(mode.color(bg)));
            }
        }
        if area.width < 20 || area.height < 8 {
            return;
        }
        let entries = self.entries();
        let scene_of = |c: SceneChoice| match c {
            SceneChoice::Auto => auto_scene,
            SceneChoice::Fixed(kind) => kind,
        };
        // Miniaturas: ~16:9 (las celdas son el doble de altas que anchas).
        let show_strip = area.height >= 22;
        let thumb_w = (area.width / 5).clamp(14, 34);
        let thumb_h = (thumb_w * 9 / 32).max(3);
        let strip_h = if show_strip { thumb_h + 2 } else { 0 };
        let info_h = 5u16;
        let hero_h = area.height.saturating_sub(1 + info_h + strip_h).max(3);
        let dim = bg.mix(Rgb::WHITE, 0.5);
        let bright = bg.mix(Rgb::WHITE, 0.95);
        let accent = pal.petal.mix(Rgb::WHITE, 0.25);

        // Fila de arriba: título y búsqueda a la izquierda, teclas a la derecha.
        let search = if self.query.is_empty() { "escribe para buscar".to_string() } else { format!("buscar: {}▏", self.query) };
        let mut x = put(buf, area, mode, area.x + 1, area.y, "✿ Escenas", accent, true);
        x = put(buf, area, mode, x + 3, area.y, &search, if self.query.is_empty() { dim } else { bright }, false);
        let keys = "←→ elegir   Enter poner   Esc volver";
        let kx = area.right().saturating_sub(Span::raw(keys).width() as u16 + 1).max(x + 2);
        put(buf, area, mode, kx, area.y, keys, dim, false);

        // La escena elegida, en grande y en vivo.
        let hero_area = Rect { x: area.x, y: area.y + 1, width: area.width, height: hero_h };
        let selected = entries.get(self.cursor).copied();
        match selected {
            Some(choice) => {
                hero.resize(hero_area.width as usize, hero_area.height as usize);
                stage.draw(scene_of(choice), hero, pal);
                filter.apply(hero, time);
                hero.render(buf, hero_area, mode);
            }
            None => {
                let text = format!("ninguna escena con «{}»", self.query);
                let tx = area.x + area.width.saturating_sub(Span::raw(text.as_str()).width() as u16) / 2;
                put(buf, area, mode, tx, hero_area.y + hero_h / 2, &text, dim, false);
            }
        }

        // Ficha: ícono y nombre, descripción, ánimos y si está en la lista.
        let iy = hero_area.bottom();
        if let Some(choice) = selected {
            let (icon, name, blurb, moods) = match choice {
                SceneChoice::Auto => (
                    "✨".to_string(),
                    "Automática".to_string(),
                    format!("Cada canción elige su escena según tu lista. Ahora: {}", auto_scene.name()),
                    playlist.summary(),
                ),
                SceneChoice::Fixed(kind) => {
                    let moods: Vec<&str> = kind.moods().iter().map(|m| m.name()).collect();
                    let list = if playlist.contains(kind) { "en tu lista" } else { "fuera de tu lista" };
                    let mut title: Vec<char> = kind.name().chars().collect();
                    if let Some(first) = title.first_mut() {
                        *first = first.to_uppercase().next().unwrap_or(*first);
                    }
                    (kind.icon().to_string(), title.into_iter().collect(), kind.blurb().to_string(), format!("sale con: {}   ·   {list}", moods.join(", ")))
                }
            };
            let x = put(buf, area, mode, area.x + 2, iy + 1, &icon, bright, false);
            put(buf, area, mode, x + 2, iy + 1, &name, accent, true);
            let count = format!("{} / {}", self.cursor + 1, entries.len());
            let cx = area.right().saturating_sub(Span::raw(count.as_str()).width() as u16 + 2);
            put(buf, area, mode, cx, iy + 1, &count, dim, false);
            put(buf, area, mode, area.x + 2, iy + 2, &blurb, bright.mix(bg, 0.15), false);
            put(buf, area, mode, area.x + 2, iy + 3, &moods, dim, false);
        }

        // Carrusel de miniaturas, con la elegida al centro cuando se puede.
        if show_strip && !entries.is_empty() {
            let gap = 2u16;
            let fit = ((area.width + gap) / (thumb_w + gap)).max(1) as usize;
            let visible = fit.min(entries.len());
            let start = self.cursor.saturating_sub(visible / 2).min(entries.len() - visible);
            let total_w = visible as u16 * thumb_w + (visible as u16).saturating_sub(1) * gap;
            let x0 = area.x + area.width.saturating_sub(total_w) / 2;
            let ty = area.bottom() - strip_h;
            for (slot, i) in (start..start + visible).enumerate() {
                let choice = entries[i];
                let tx = x0 + slot as u16 * (thumb_w + gap);
                let rect = Rect { x: tx, y: ty, width: thumb_w, height: thumb_h };
                thumb.resize(thumb_w as usize, thumb_h as usize);
                stage.draw(scene_of(choice), thumb, pal);
                if i != self.cursor {
                    thumb.dim(0.7);
                }
                thumb.render(buf, rect, mode);
                let label = match choice {
                    SceneChoice::Auto => "automática".to_string(),
                    SceneChoice::Fixed(kind) => kind.name().to_string(),
                };
                let label: String = label.chars().take(thumb_w as usize).collect();
                let lx = tx + thumb_w.saturating_sub(Span::raw(label.as_str()).width() as u16) / 2;
                let chosen = i == self.cursor;
                put(buf, area, mode, lx, ty + thumb_h, &label, if chosen { accent } else { dim }, chosen);
                if chosen {
                    // Marco alrededor de la elegida.
                    let frame = Style::new().fg(mode.color(accent));
                    for fx in tx..tx + thumb_w {
                        if ty > area.y {
                            buf[(fx, ty - 1)].set_char('▁').set_style(frame);
                        }
                    }
                    for fy in ty..ty + thumb_h {
                        if tx > area.x {
                            buf[(tx - 1, fy)].set_char('▕').set_style(frame);
                        }
                        if tx + thumb_w < area.right() {
                            buf[(tx + thumb_w, fy)].set_char('▏').set_style(frame);
                        }
                    }
                }
            }
        }
    }
}

/// Escribe `text` desde (x, y) sin pasarse de `clip`. Devuelve la columna donde terminó.
#[allow(clippy::too_many_arguments)]
fn put(buf: &mut Buffer, clip: Rect, mode: ColorMode, x: u16, y: u16, text: &str, fg: Rgb, bold: bool) -> u16 {
    let mut col = x;
    for ch in text.chars() {
        let width = Span::raw(ch.to_string()).width() as u16;
        if col + width.max(1) > clip.right() || y >= clip.bottom() {
            break;
        }
        let cell = &mut buf[(col, y)];
        cell.set_char(ch);
        cell.fg = mode.color(fg);
        if bold {
            cell.modifier.insert(Modifier::BOLD);
        }
        col += width.max(1);
    }
    col
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::KeyEventKind;

    fn press(code: KeyCode) -> KeyEvent {
        KeyEvent { code, modifiers: KeyModifiers::NONE, kind: KeyEventKind::Press, state: crossterm::event::KeyEventState::NONE }
    }

    fn typed(g: &mut Gallery, text: &str) {
        for c in text.chars() {
            g.key(press(KeyCode::Char(c)));
        }
    }

    #[test]
    fn opens_on_the_current_scene_and_wraps_around() {
        let mut g = Gallery::new(SceneChoice::Fixed(SceneKind::Storm));
        assert_eq!(g.selected(), Some(SceneChoice::Fixed(SceneKind::Storm)));
        let mut g2 = Gallery::new(SceneChoice::Auto);
        g2.key(press(KeyCode::Left));
        assert_eq!(g2.selected(), Some(SceneChoice::Fixed(*SceneKind::ALL.last().unwrap())));
        g.key(press(KeyCode::Right));
        assert_ne!(g.selected(), Some(SceneChoice::Fixed(SceneKind::Storm)));
    }

    #[test]
    fn typing_searches_names_blurbs_and_moods_without_accents() {
        let mut g = Gallery::new(SceneChoice::Auto);
        typed(&mut g, "callejon");
        assert_eq!(g.entries(), [SceneChoice::Fixed(SceneKind::Alley)]);
        g.key(press(KeyCode::Esc));
        assert!(g.query().is_empty(), "Esc primero borra la búsqueda");
        typed(&mut g, "triste");
        let sad = g.entries();
        assert!(sad.contains(&SceneChoice::Fixed(SceneKind::Lanterns)) && sad.contains(&SceneChoice::Fixed(SceneKind::Ocean)));
        assert!(!sad.contains(&SceneChoice::Fixed(SceneKind::Concert)));
        for _ in 0..6 {
            g.key(press(KeyCode::Backspace));
        }
        typed(&mut g, "lluvia");
        assert!(g.entries().contains(&SceneChoice::Fixed(SceneKind::Lofi)));
        typed(&mut g, "zzz");
        assert!(g.entries().is_empty() && g.selected().is_none());
        assert_eq!(g.key(press(KeyCode::Enter)), Action::Stay);
    }

    #[test]
    fn enter_chooses_and_escape_closes() {
        let mut g = Gallery::new(SceneChoice::Fixed(SceneKind::Pond));
        assert_eq!(g.key(press(KeyCode::Enter)), Action::Choose(SceneChoice::Fixed(SceneKind::Pond)));
        assert_eq!(g.key(press(KeyCode::Esc)), Action::Close);
    }

    #[test]
    fn draws_at_many_sizes() {
        use crate::garden::Garden;
        let stage = Stage::new(1, Garden::new(1, 3, None));
        let pal = Palette::default();
        let (mut hero, mut thumb) = (Canvas::new(1, 1), Canvas::new(1, 1));
        for (w, h) in [(10, 5), (40, 12), (80, 24), (120, 40), (220, 60)] {
            let area = Rect::new(0, 0, w, h);
            let mut buf = Buffer::empty(area);
            let mut g = Gallery::new(SceneChoice::Auto);
            g.draw(&mut buf, area, &stage, SceneKind::Garden, &Playlist::default(), Filter::None, 0.0, &pal, ColorMode::True, &mut hero, &mut thumb);
            typed(&mut g, "zzz");
            g.draw(&mut buf, area, &stage, SceneKind::Garden, &Playlist::default(), Filter::Crt, 0.0, &pal, ColorMode::True, &mut hero, &mut thumb);
        }
    }
}

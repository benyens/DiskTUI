//! Interfaz común de las escenas: el jardín, el sistema solar, el océano, la ciudad, la fogata, el tren, el fondo del mar, los fuegos artificiales, los cerezos, el cuarto lofi, las mariposas
//! y la aurora boreal.

use crate::analysis::Bands;
use crate::canvas::Canvas;
use crate::mood::Mood;
use crate::palette::Palette;

/// Datos de un cuadro, iguales para todas las escenas.
pub struct Frame<'a> {
    pub dt: f32,
    pub bands: &'a Bands,
    /// Avance de la canción en 0..1, si se conoce.
    pub progress: Option<f32>,
    /// Duración en segundos (o una estimación).
    pub song_len: f32,
    pub playing: bool,
}

pub trait Scene {
    /// Avanza la simulación. `w` y `h`: tamaño del lienzo en celdas.
    fn update(&mut self, frame: &Frame, w: usize, h: usize);
    fn draw(&self, canvas: &mut Canvas, pal: &Palette);
    /// Cambió la canción: la escena se deshace y vuelve a empezar.
    fn new_track(&mut self);
    /// Un click del mouse en (`x`, `y`), en fracciones del lienzo (0 arriba a la izquierda).
    fn poke(&mut self, _x: f32, _y: f32) {}
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SceneKind {
    Garden,
    Cosmos,
    Ocean,
    City,
    Campfire,
    Train,
    Reef,
    Fireworks,
    Sakura,
    Lofi,
    Aurora,
    Meadow,
    Coast,
    Forest,
    Concert,
    Alley,
    Pond,
    Storm,
    Village,
    Balloons,
    Album,
    Synth,
    Lanterns,
    Window,
    Warp,
    Fair,
    Desert,
    Spectrum,
}

impl SceneKind {
    /// Todas las escenas, en el orden de la tecla `e`.
    pub const ALL: [SceneKind; 28] = [
        SceneKind::Garden,
        SceneKind::Cosmos,
        SceneKind::Ocean,
        SceneKind::City,
        SceneKind::Campfire,
        SceneKind::Train,
        SceneKind::Reef,
        SceneKind::Fireworks,
        SceneKind::Sakura,
        SceneKind::Lofi,
        SceneKind::Aurora,
        SceneKind::Meadow,
        SceneKind::Coast,
        SceneKind::Forest,
        SceneKind::Concert,
        SceneKind::Alley,
        SceneKind::Pond,
        SceneKind::Storm,
        SceneKind::Village,
        SceneKind::Balloons,
        SceneKind::Album,
        SceneKind::Synth,
        SceneKind::Lanterns,
        SceneKind::Window,
        SceneKind::Warp,
        SceneKind::Fair,
        SceneKind::Desert,
        SceneKind::Spectrum,
    ];

    /// Las letras van arriba: abajo está lo importante de la escena (el tocadiscos).
    pub fn lyrics_on_top(self) -> bool {
        matches!(self, SceneKind::Lofi)
    }

    pub fn parse(name: &str) -> Option<Self> {
        match name.to_lowercase().as_str() {
            "jardin" | "jardín" | "flores" | "garden" => Some(SceneKind::Garden),
            "sistema" | "solar" | "sistema-solar" | "cosmos" | "espacio" => Some(SceneKind::Cosmos),
            "ciudad" | "city" | "edificios" => Some(SceneKind::City),
            "fogata" | "fuego" | "campamento" | "campfire" => Some(SceneKind::Campfire),
            "tren" | "train" | "tren nocturno" => Some(SceneKind::Train),
            "fondo" | "fondo del mar" | "submarino" | "acuario" | "reef" => Some(SceneKind::Reef),
            "fuegos" | "fuegos artificiales" | "hanabi" | "lago" | "fireworks" => Some(SceneKind::Fireworks),
            "cerezos" | "cerezo" | "sakura" => Some(SceneKind::Sakura),
            "lofi" | "cuarto" | "cuarto lofi" | "gato" => Some(SceneKind::Lofi),
            "aurora" | "aurora boreal" => Some(SceneKind::Aurora),
            "mariposas" | "mariposa" | "pradera" | "butterflies" => Some(SceneKind::Meadow),
            "ruta" | "ruta costera" | "auto" | "costa" => Some(SceneKind::Coast),
            "bosque" | "forest" => Some(SceneKind::Forest),
            "concierto" | "concert" | "escenario" => Some(SceneKind::Concert),
            "callejon" | "callejón" | "alley" | "tokio" => Some(SceneKind::Alley),
            "estanque" | "koi" | "kois" => Some(SceneKind::Pond),
            "tormenta" | "storm" | "barco" => Some(SceneKind::Storm),
            "nieve" | "pueblo" | "invierno" | "snow" => Some(SceneKind::Village),
            "globos" | "globo" | "balloons" => Some(SceneKind::Balloons),
            "portada" | "caratula" | "carátula" | "album" | "cover" => Some(SceneKind::Album),
            "synthwave" | "neon" | "neón" | "retro" | "ochentas" => Some(SceneKind::Synth),
            "linternas" | "linterna" | "faroles" | "lanterns" => Some(SceneKind::Lanterns),
            "ventana" | "lluvia" | "ventana con lluvia" | "window" => Some(SceneKind::Window),
            "hiperespacio" | "warp" | "nave" | "salto" => Some(SceneKind::Warp),
            "feria" | "rueda" | "rueda de la fortuna" | "fair" => Some(SceneKind::Fair),
            "desierto" | "dunas" | "camellos" | "via lactea" | "vía láctea" | "desert" => Some(SceneKind::Desert),
            "espectro" | "spectrum" | "barras" | "analizador" | "ecualizador" | "osciloscopio" => Some(SceneKind::Spectrum),
            "oceano" | "océano" | "mar" | "velero" | "ocean" => Some(SceneKind::Ocean),
            _ => None,
        }
    }

    /// Nombre para mostrar.
    pub fn name(self) -> &'static str {
        match self {
            SceneKind::Garden => "jardín",
            SceneKind::Cosmos => "sistema solar",
            SceneKind::Ocean => "océano",
            SceneKind::City => "ciudad",
            SceneKind::Campfire => "fogata",
            SceneKind::Train => "tren nocturno",
            SceneKind::Reef => "fondo del mar",
            SceneKind::Fireworks => "fuegos artificiales",
            SceneKind::Sakura => "cerezos",
            SceneKind::Lofi => "cuarto lofi",
            SceneKind::Aurora => "aurora boreal",
            SceneKind::Meadow => "mariposas",
            SceneKind::Coast => "ruta costera",
            SceneKind::Forest => "bosque",
            SceneKind::Concert => "concierto",
            SceneKind::Alley => "callejón",
            SceneKind::Pond => "estanque",
            SceneKind::Storm => "tormenta",
            SceneKind::Village => "pueblo nevado",
            SceneKind::Balloons => "globos",
            SceneKind::Album => "portada",
            SceneKind::Synth => "synthwave",
            SceneKind::Lanterns => "linternas",
            SceneKind::Window => "ventana con lluvia",
            SceneKind::Warp => "hiperespacio",
            SceneKind::Fair => "feria",
            SceneKind::Desert => "desierto",
            SceneKind::Spectrum => "espectro",
        }
    }

    /// Un emoji para la cartelera de escenas.
    pub fn icon(self) -> &'static str {
        match self {
            SceneKind::Garden => "🌱",
            SceneKind::Cosmos => "🪐",
            SceneKind::Ocean => "⛵",
            SceneKind::City => "🌆",
            SceneKind::Campfire => "🔥",
            SceneKind::Train => "🚆",
            SceneKind::Reef => "🪼",
            SceneKind::Fireworks => "🎆",
            SceneKind::Sakura => "🌸",
            SceneKind::Lofi => "🐈",
            SceneKind::Aurora => "🌌",
            SceneKind::Meadow => "🦋",
            SceneKind::Coast => "🚗",
            SceneKind::Forest => "🌳",
            SceneKind::Concert => "🎤",
            SceneKind::Alley => "🏮",
            SceneKind::Pond => "🐟",
            SceneKind::Storm => "⛈",
            SceneKind::Village => "🏘",
            SceneKind::Balloons => "🎈",
            SceneKind::Album => "💿",
            SceneKind::Synth => "🌇",
            SceneKind::Lanterns => "🏮",
            SceneKind::Window => "🌧",
            SceneKind::Warp => "🚀",
            SceneKind::Fair => "🎡",
            SceneKind::Desert => "🐪",
            SceneKind::Spectrum => "📊",
        }
    }

    /// Una línea que cuenta de qué se trata, para la cartelera de escenas.
    pub fn blurb(self) -> &'static str {
        match self {
            SceneKind::Garden => "Un brote sale de la tierra y florece con la canción",
            SceneKind::Cosmos => "Estrellas, un sol y planetas al azar que giran al compás",
            SceneKind::Ocean => "Un velero cruza el mar hasta el faro",
            SceneKind::City => "Edificios que suben y ventanas que siguen la música",
            SceneKind::Campfire => "Una fogata que arde al ritmo y queda en brasas al final",
            SceneKind::Train => "De noche en el tren: un poste cruza la ventana en cada pulso",
            SceneKind::Reef => "Medusas en el fondo del mar que laten con el bombo",
            SceneKind::Fireworks => "Un festival de verano junto al lago, con fuegos en cada golpe",
            SceneKind::Sakura => "Un cerezo florece y suelta pétalos con cada golpe",
            SceneKind::Lofi => "Lluvia en la ventana, un gato al compás y un tocadiscos con la carátula",
            SceneKind::Aurora => "Cortinas de luz sobre un lago helado",
            SceneKind::Meadow => "Una migración de mariposas que cruza la pradera hacia arriba",
            SceneKind::Coast => "Un auto maneja junto al mar; el tempo pone la velocidad",
            SceneKind::Forest => "Un bosque que brota, crece y florece durante la canción",
            SceneKind::Concert => "Pantalla LED, luces que barren al ritmo y un público que salta",
            SceneKind::Alley => "Neón, faroles y lluvia en un callejón japonés",
            SceneKind::Pond => "Kois que nadan entre nenúfares y flores de loto",
            SceneKind::Storm => "Un barco entre olas que crecen con los graves, y relámpagos",
            SceneKind::Village => "Un pueblo nevado que enciende sus ventanas; en el clímax, la campana",
            SceneKind::Balloons => "Globos aerostáticos que suben sobre un valle de cultivos",
            SceneKind::Album => "La carátula de lo que suena, en pixel art, que se enfoca con el coro",
            SceneKind::Synth => "Sol retro y una cuadrícula de neón que corre al ritmo",
            SceneKind::Lanterns => "Linternas de papel que suben desde un lago y llenan el cielo",
            SceneKind::Window => "Lluvia en el vidrio, la ciudad desenfocada afuera y una vela en el alféizar",
            SceneKind::Warp => "Estrellas que se estiran en rayas a la velocidad de la canción, desde la cabina",
            SceneKind::Fair => "Una rueda de la fortuna de noche con sus luces al compás y un carrusel",
            SceneKind::Desert => "La vía láctea sobre las dunas y una caravana de camellos que cruza al compás",
            SceneKind::Spectrum => "El analizador de toda la vida: barras por frecuencia, tapitas que caen y osciloscopio",
        }
    }

    /// Los ánimos con los que sale en automática.
    pub fn moods(self) -> Vec<Mood> {
        Mood::ALL.into_iter().filter(|m| SceneKind::for_mood_all(*m).contains(&self)).collect()
    }

    /// Nombre para la configuración y la línea de comandos.
    pub fn key(self) -> &'static str {
        match self {
            SceneKind::Garden => "jardin",
            SceneKind::Cosmos => "sistema",
            SceneKind::Ocean => "oceano",
            SceneKind::City => "ciudad",
            SceneKind::Campfire => "fogata",
            SceneKind::Train => "tren",
            SceneKind::Reef => "fondo",
            SceneKind::Fireworks => "fuegos",
            SceneKind::Sakura => "cerezos",
            SceneKind::Lofi => "lofi",
            SceneKind::Aurora => "aurora",
            SceneKind::Meadow => "mariposas",
            SceneKind::Coast => "ruta",
            SceneKind::Forest => "bosque",
            SceneKind::Concert => "concierto",
            SceneKind::Alley => "callejon",
            SceneKind::Pond => "estanque",
            SceneKind::Storm => "tormenta",
            SceneKind::Village => "nieve",
            SceneKind::Balloons => "globos",
            SceneKind::Album => "portada",
            SceneKind::Synth => "synthwave",
            SceneKind::Lanterns => "linternas",
            SceneKind::Window => "ventana",
            SceneKind::Warp => "hiperespacio",
            SceneKind::Fair => "feria",
            SceneKind::Desert => "desierto",
            SceneKind::Spectrum => "espectro",
        }
    }

    /// Las escenas que le van a cada ánimo, para el modo automático. La primera es la de
    /// siempre; las demás se reparten entre canciones.
    pub fn for_mood_all(mood: Mood) -> &'static [SceneKind] {
        match mood {
            Mood::Happy => &[SceneKind::Garden, SceneKind::Fireworks, SceneKind::Sakura, SceneKind::Meadow, SceneKind::Coast, SceneKind::Forest, SceneKind::Concert, SceneKind::Pond, SceneKind::Balloons, SceneKind::Album, SceneKind::Warp, SceneKind::Fair, SceneKind::Spectrum],
            Mood::Serene => &[SceneKind::Campfire, SceneKind::Reef, SceneKind::Sakura, SceneKind::Aurora, SceneKind::Meadow, SceneKind::Forest, SceneKind::Pond, SceneKind::Village, SceneKind::Balloons, SceneKind::Lanterns, SceneKind::Desert],
            Mood::Sad => &[SceneKind::Ocean, SceneKind::Train, SceneKind::Lofi, SceneKind::Alley, SceneKind::Village, SceneKind::Lanterns, SceneKind::Window],
            Mood::Nostalgic => &[SceneKind::Cosmos, SceneKind::Train, SceneKind::Fireworks, SceneKind::Lofi, SceneKind::Aurora, SceneKind::Coast, SceneKind::Alley, SceneKind::Village, SceneKind::Album, SceneKind::Synth, SceneKind::Lanterns, SceneKind::Window, SceneKind::Fair, SceneKind::Desert],
            Mood::Intense => &[SceneKind::City, SceneKind::Coast, SceneKind::Concert, SceneKind::Storm, SceneKind::Synth, SceneKind::Warp, SceneKind::Spectrum],
        }
    }

    /// La escena principal de cada ánimo.
    pub fn for_mood(mood: Mood) -> Self {
        Self::for_mood_all(mood)[0]
    }

    /// La escena para esta canción: entre las que le van a su ánimo, una fija por canción
    /// (`salt` sale del título y el artista), para que no se repita siempre la misma.
    #[cfg(test)]
    pub fn for_song(mood: Mood, salt: u64) -> Self {
        let options = Self::for_mood_all(mood);
        options[(salt % options.len() as u64) as usize]
    }

    /// Número fijo para una canción, para [`SceneKind::for_song`].
    pub fn salt(artist: &str, title: &str) -> u64 {
        // FNV-1a: estable entre versiones, a diferencia del hash de la biblioteca estándar.
        artist.bytes().chain([0]).chain(title.bytes()).fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x0100_0000_01b3))
    }

}

/// Lo que elige el usuario: una escena fija, o que la elija la canción según su ánimo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SceneChoice {
    Auto,
    Fixed(SceneKind),
}

impl SceneChoice {
    pub fn parse(name: &str) -> Option<Self> {
        match name.to_lowercase().as_str() {
            "auto" | "automatica" | "automática" => Some(SceneChoice::Auto),
            other => SceneKind::parse(other).map(SceneChoice::Fixed),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            SceneChoice::Auto => "automática",
            SceneChoice::Fixed(kind) => kind.name(),
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            SceneChoice::Auto => "auto",
            SceneChoice::Fixed(kind) => kind.key(),
        }
    }

    /// Orden en que se recorren las opciones, en el menú y con la tecla `e`.
    const ORDER: [SceneChoice; 29] = [
        SceneChoice::Auto,
        SceneChoice::Fixed(SceneKind::Garden),
        SceneChoice::Fixed(SceneKind::Cosmos),
        SceneChoice::Fixed(SceneKind::Ocean),
        SceneChoice::Fixed(SceneKind::City),
        SceneChoice::Fixed(SceneKind::Campfire),
        SceneChoice::Fixed(SceneKind::Train),
        SceneChoice::Fixed(SceneKind::Reef),
        SceneChoice::Fixed(SceneKind::Fireworks),
        SceneChoice::Fixed(SceneKind::Sakura),
        SceneChoice::Fixed(SceneKind::Lofi),
        SceneChoice::Fixed(SceneKind::Aurora),
        SceneChoice::Fixed(SceneKind::Meadow),
        SceneChoice::Fixed(SceneKind::Coast),
        SceneChoice::Fixed(SceneKind::Forest),
        SceneChoice::Fixed(SceneKind::Concert),
        SceneChoice::Fixed(SceneKind::Alley),
        SceneChoice::Fixed(SceneKind::Pond),
        SceneChoice::Fixed(SceneKind::Storm),
        SceneChoice::Fixed(SceneKind::Village),
        SceneChoice::Fixed(SceneKind::Balloons),
        SceneChoice::Fixed(SceneKind::Album),
        SceneChoice::Fixed(SceneKind::Synth),
        SceneChoice::Fixed(SceneKind::Lanterns),
        SceneChoice::Fixed(SceneKind::Window),
        SceneChoice::Fixed(SceneKind::Warp),
        SceneChoice::Fixed(SceneKind::Fair),
        SceneChoice::Fixed(SceneKind::Desert),
        SceneChoice::Fixed(SceneKind::Spectrum),
    ];

    /// Avanza (`step` = 1) o retrocede (−1) en el orden, dando la vuelta en los extremos.
    pub fn step(self, step: i32) -> Self {
        let n = Self::ORDER.len() as i32;
        let i = Self::ORDER.iter().position(|c| *c == self).unwrap_or(0) as i32;
        Self::ORDER[(i + step).rem_euclid(n) as usize]
    }

    /// La siguiente: automática y todas las escenas, y de vuelta.
    pub fn next(self) -> Self {
        self.step(1)
    }

    /// La escena a mostrar con este ánimo.
    pub fn resolve(self, mood: Mood) -> SceneKind {
        match self {
            SceneChoice::Auto => SceneKind::for_mood(mood),
            SceneChoice::Fixed(kind) => kind,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn choice_cycles_through_every_scene_and_back_to_auto() {
        let mut choice = SceneChoice::Auto;
        let mut seen = Vec::new();
        for _ in 0..29 {
            seen.push(choice);
            choice = choice.next();
        }
        assert_eq!(choice, SceneChoice::Auto);
        assert_eq!(seen.len(), 29);
        for kind in SceneKind::ALL {
            assert!(seen.contains(&SceneChoice::Fixed(kind)));
            assert_eq!(SceneChoice::parse(kind.key()), Some(SceneChoice::Fixed(kind)));
        }
        assert_eq!(SceneChoice::parse("auto"), Some(SceneChoice::Auto));

        // Hacia atrás deshace lo de hacia adelante, también en los extremos.
        for choice in SceneChoice::ORDER {
            assert_eq!(choice.step(1).step(-1), choice);
            assert_eq!(choice.step(-1).step(1), choice);
        }
        assert_eq!(SceneChoice::Auto.step(1), SceneChoice::Fixed(SceneKind::Garden));
        assert_eq!(SceneChoice::Auto.step(-1), SceneChoice::Fixed(SceneKind::Spectrum));
        // Todas las escenas están en el orden.
        for kind in SceneKind::ALL {
            assert!(SceneChoice::ORDER.contains(&SceneChoice::Fixed(kind)), "{kind:?}");
        }
        assert_eq!(SceneChoice::parse("nada"), None);
    }

    #[test]
    fn every_scene_is_reachable_in_auto_mode() {
        let scenes: Vec<SceneKind> = Mood::ALL.into_iter().flat_map(|m| SceneKind::for_mood_all(m).iter().copied()).collect();
        for kind in SceneKind::ALL {
            assert!(scenes.contains(&kind), "{kind:?} no sale nunca");
        }
        assert_eq!(SceneChoice::Fixed(SceneKind::City).resolve(Mood::Happy), SceneKind::City);
    }

    #[test]
    fn each_song_keeps_its_scene_and_songs_spread_over_the_options() {
        let a = SceneKind::salt("Banda", "Tema uno");
        assert_eq!(a, SceneKind::salt("Banda", "Tema uno"));
        assert_ne!(a, SceneKind::salt("Banda", "Tema dos"));
        let picks: std::collections::HashSet<SceneKind> =
            (0..200).map(|i| SceneKind::for_song(Mood::Serene, SceneKind::salt("x", &i.to_string()))).collect();
        assert_eq!(picks.len(), SceneKind::for_mood_all(Mood::Serene).len(), "{picks:?}");
        let first = SceneKind::for_song(Mood::Intense, a);
        for _ in 0..3 {
            assert_eq!(SceneKind::for_song(Mood::Intense, a), first);
        }
    }
}

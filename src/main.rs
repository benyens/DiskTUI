//! DiskTUI: visualizador de audio en la terminal. Una planta crece desde la tierra con los
//! graves y florece con los medios y agudos, con los colores de la carátula.

mod analysis;
mod audio;
mod aurora;
mod campfire;
mod canvas;
mod city;
mod clip;
mod capture;
mod color;
mod cosmos;
mod demo;
mod diagnose;
mod favorites;
mod filter;
mod gallery;
mod features;
mod fireworks;
mod garden;
mod herbarium;
mod idle;
mod karaoke;
mod lyrics;
mod coast;
mod spectrum;
mod desert;
mod fair;
mod video;
mod warp;
mod window;
mod wrapped;
mod lanterns;
mod synth;
mod album;
mod balloons;
mod bigclock;
mod snow;
mod storm;
mod koi;
mod alley;
mod concert;
mod forest;
mod lofi;
mod meadow;
mod menu;
#[cfg(windows)]
mod media_windows;
mod meta;
mod moment;
mod mood;
mod ocean;
mod palette;
mod paths;
mod pins;
mod playlist;
mod plant;
mod poster;
mod postcard;
mod power;
mod reef;
mod rhythm;
mod sakura;
mod render;
mod scene;
mod scenery;
mod session;
mod shortcuts;
mod sleep;
mod spotify;
mod stage;
mod summary;
mod steady;
mod structure;
mod text;
mod train;
mod transition;
mod tuning;
#[cfg(all(target_os = "macos", feature = "tap-app"))]
mod tap_macos;
mod ui;

use std::path::PathBuf;
use std::time::{Duration, Instant};

use anyhow::{Result, bail};
use crossterm::event::{
    self, DisableBracketedPaste, DisableMouseCapture, EnableBracketedPaste, EnableMouseCapture, Event, KeyCode,
    KeyEventKind, KeyModifiers, MouseButton, MouseEventKind,
};
use ratatui::DefaultTerminal;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use canvas::Canvas;
use color::ColorMode;
use menu::{MenuResult, Settings, Source};
use mood::Mood;
use palette::Palette;
use garden::Garden;
use scene::{Frame, SceneChoice, SceneKind};
use stage::Stage;
use session::Session;

/// Segundos que saltan las flechas.
const SEEK_STEP: f32 = 10.0;

const HELP: &str = "\
DiskTUI: tu música, creciendo en la terminal.

USO
  disktui                   Abre el menú de inicio (por defecto: Spotify)
  disktui <archivo>         Reproduce un archivo (mp3, flac, wav, ogg, m4a)
  disktui --spotify         Visualiza lo que suena en la app de Spotify
  disktui --apple-music     Lo mismo con Apple Music (experimental)
  disktui --demo            Animación con señal sintética, sin audio
  disktui --herbario        Muestra las flores de las canciones que ya escuchaste
  disktui --diagnostico     Prueba el modo Spotify paso a paso y dice qué falla

OPCIONES
  --lista <escenas>         En automática, solo estas escenas (ej. ruta,bosque,nieve)
  --orden <modo>            Cómo se turnan en automática: animo, azar u orden
  --en-climax               En automática, cambia también de escena en los clímax
  --escena <nombre>         auto (según el ánimo), jardin, sistema, oceano, ciudad,
                            fogata, tren, fondo, fuegos, cerezos, lofi, aurora, mariposas,
                            ruta, bosque, concierto, callejon, estanque, tormenta,
                            nieve, globos, portada, synthwave, linternas,
                            ventana, hiperespacio, feria o desierto
  --fps <n>                 Cuadros por segundo (por defecto 60)
  --petalos <n>             Pétalos de la flor principal, 3 a 12 (por defecto según la canción)
  --flores <n>              Cantidad de flores, 1 a 3 (por defecto 3)
  --velocidad <x>           Qué tan rápido crece la escena; 2 = el doble (por defecto 1)
  --animo <nombre>          Fija el clima: alegre, serena, nostalgica, triste o intensa
                            (por defecto lo decide la canción)
  --caratula                Muestra la carátula del disco en una esquina
  --mini                    Para un panel chico (tmux): HUD de una línea, una flor, 30 FPS
  --sin-tarjeta             No muestra el título grande al empezar cada canción
  --hora-real               El cielo sigue la hora de tu reloj: de noche, noche
  --letras                  Letras sincronizadas desde LRCLIB (pide la letra a internet)
  --ahorro                  Gasta menos batería: 30 FPS como máximo
  --dormir <minutos>        Temporizador: baja el volumen al final y pausa
  --reloj                   Muestra la hora en grande sobre la escena (tecla o)
  --filtro <nombre>         Filtro de imagen: ninguno, crt, pelicula, sueno, noir, retro, ascii o matrix
  --hora <HH:MM>            Fija la hora del cielo (para probar cómo se ve)
  --transicion <nombre>     Entre canciones: auto (una distinta cada vez), fundido,
                            mariposas, petalos, iris, ola o destellos
  --sin-hud                 Oculta el HUD (título, barra de reproducción)
  --dispositivo <nombre>    Modo Spotify: captura desde esa entrada (ej. \"BlackHole\")
  --global                  Modo Spotify: captura todo el audio del sistema
  -h, --help                Esta ayuda

TECLAS
  ?          atajos: todas las teclas a la vista
  q / Esc    salir          espacio   pausa
  + / -      volumen        h         mostrar u ocultar el HUD
  e          cambiar de escena (automática y todas las escenas)
  /          cartelera de escenas: todas en vivo, con búsqueda
  j          minijuego de ritmo: ← ↓ ↑ → al compás (c calibra, [ ] sincronía, Esc sale)
  x          sacar de tu lista la escena que se ve (o agregarla)
  E          fijar la escena que se ve para esta canción (o soltarla)
  g          grabar un GIF de 8 segundos en ~/Pictures/DiskTUI
  v          historia vertical (9:16) con carátula y título: MP4 con sonido si tienes
             ffmpeg instalado; si no, GIF
  d          panel de detalles: qué entendió de la canción, la fuente de audio,
             los avisos completos y cómo corregir el ánimo
  c          mostrar u ocultar la carátula
  t          encender o apagar la tarjeta con el título de cada canción
  l          encender o apagar las letras sincronizadas
  k          karaoke: la línea que suena en letras grandes al centro
  click      cada escena responde: un fuego artificial, una mariposa, un pez, un cometa…
  ← / →      retroceder / adelantar 10 segundos (archivo, Spotify, Apple Music)
  n / p      canción siguiente / anterior (Spotify y Apple Music)
  s          guardar una postal PNG en ~/Pictures/DiskTUI
  w          fondo de pantalla 4K de la escena que suena (PNG, pixel art)
  f          marcar o desmarcar la canción como favorita (★ en el herbario)
  a          aleatorio en Spotify o Apple Music (encender o apagar)
  r          repetir en Spotify o Apple Music
  z          temporizador para dormir: 15, 30, 45, 60, 90 minutos o apagado
  o          reloj grande (aparece solo tras un rato en pausa)
  i          filtro de imagen: CRT, película, sueño, noir, retro, ASCII, Matrix o ninguno
  m          volver al menú
";

enum Mode {
    File(PathBuf),
    Spotify,
    Music,
    Demo,
    Diagnose,
    Herbarium,
}

struct Args {
    /// `None` = sin fuente en la línea de comandos: se abre el menú.
    mode: Option<Mode>,
    fps: u32,
    petals: Option<u32>,
    flowers: Option<u32>,
    scene: Option<SceneChoice>,
    /// `--lista` y `--orden`: la lista de escenas de la automática.
    playlist: Option<String>,
    order: Option<playlist::Order>,
    /// `--en-climax`: cambiar de escena también en los clímax.
    on_climax: bool,
    speed: Option<f32>,
    mood: Option<Mood>,
    hud: bool,
    /// Mostrar la carátula en una esquina.
    cover: bool,
    /// Tarjeta con el título al empezar cada canción.
    card: bool,
    /// Transición entre canciones, si se pidió una.
    transition: Option<transition::Choice>,
    /// El cielo sigue el reloj; con `--hora`, una hora fija.
    clock: bool,
    hour: Option<f32>,
    /// Letras sincronizadas.
    lyrics: bool,
    /// Ahorro de batería pedido con `--ahorro`.
    saver: bool,
    /// Temporizador para dormir, en minutos.
    sleep: Option<u32>,
    /// `--reloj`: la hora en grande sobre la escena.
    big_clock: bool,
    /// `--filtro`: filtro de imagen.
    filter: Option<filter::Filter>,
    /// Modo mini, para un panel chico: HUD de una línea, una flor, 30 FPS.
    mini: bool,
    device: Option<String>,
    global: bool,
    /// Se pidió Apple Music en vez de Spotify.
    music: bool,
    /// Depuración: `--dump SEG[,ANCHOxALTO]` imprime un cuadro del demo y sale.
    dump: Option<(f32, u16, u16)>,
    /// Depuración: semilla del sistema solar en `--dump`.
    seed: Option<u64>,
}

fn parse_args() -> Result<Args> {
    let mut args = Args {
        mode: None,
        fps: 60,
        petals: None,
        flowers: None,
        scene: None,
        playlist: None,
        order: None,
        on_climax: false,
        speed: None,
        mood: None,
        hud: true,
        cover: false,
        card: true,
        transition: None,
        clock: false,
        hour: None,
        lyrics: false,
        saver: false,
        sleep: None,
        big_clock: false,
        filter: None,
        mini: false,
        device: None,
        global: false,
        music: false,
        dump: None,
        seed: None,
    };
    let mut it = std::env::args().skip(1);
    while let Some(arg) = it.next() {
        let mut value = |name: &str| it.next().ok_or_else(|| anyhow::anyhow!("falta el valor de {name}"));
        match arg.as_str() {
            "-h" | "--help" => {
                print!("{HELP}");
                std::process::exit(0);
            }
            "--spotify" => args.mode = Some(Mode::Spotify),
            "--apple-music" | "--music" => {
                args.music = true;
                // Si ya se pidió el diagnóstico, se mantiene: solo cambia la app.
                if !matches!(args.mode, Some(Mode::Diagnose)) {
                    args.mode = Some(Mode::Music);
                }
            }
            "--demo" => args.mode = Some(Mode::Demo),
            "--diagnostico" | "--diagnóstico" => args.mode = Some(Mode::Diagnose),
            "--herbario" => args.mode = Some(Mode::Herbarium),
            "--sin-hud" => args.hud = false,
            "--mini" => args.mini = true,
            "--caratula" | "--carátula" => args.cover = true,
            "--sin-tarjeta" => args.card = false,
            "--hora-real" => args.clock = true,
            "--letras" => args.lyrics = true,
            "--ahorro" => args.saver = true,
            "--reloj" => args.big_clock = true,
            "--filtro" => {
                let name = value("--filtro")?;
                args.filter = Some(filter::Filter::parse(&name).ok_or_else(|| anyhow::anyhow!("filtro desconocido: {name} (usa ninguno, crt, pelicula, sueno, noir, retro, ascii o matrix)"))?);
            }
            "--dormir" => args.sleep = Some(value("--dormir")?.parse::<u32>()?.clamp(1, 600)),
            "--hora" => {
                let text = value("--hora")?;
                let (h, m) = text.split_once(':').unwrap_or((&text, "0"));
                let (h, m): (f32, f32) = (h.trim().parse()?, m.trim().parse()?);
                args.hour = Some((h + m / 60.0).rem_euclid(24.0));
                args.clock = true;
            }
            "--transicion" | "--transición" => {
                let name = value("--transicion")?;
                args.transition = Some(transition::Choice::parse(&name).ok_or_else(|| {
                    anyhow::anyhow!("transición desconocida: {name} (usa auto, fundido, mariposas, petalos, iris, ola o destellos)")
                })?);
            }
            "--global" => args.global = true,
            "--fps" => args.fps = value("--fps")?.parse::<u32>()?.clamp(10, 240),
            "--petalos" | "--pétalos" => args.petals = Some(value("--petalos")?.parse::<u32>()?.clamp(3, 12)),
            "--escena" => {
                let name = value("--escena")?;
                args.scene = Some(
                    SceneChoice::parse(&name)
                        .ok_or_else(|| anyhow::anyhow!("escena desconocida: {name} (usa auto, jardin, sistema, oceano, ciudad, fogata, tren, fondo, fuegos, cerezos, lofi, aurora, mariposas, ruta, bosque, concierto, callejon, estanque, tormenta, nieve, globos, portada, synthwave, linternas, ventana, hiperespacio, feria o desierto)"))?,
                );
            }
            "--lista" => {
                let list = value("--lista")?;
                if let Some(bad) = list.split(',').map(str::trim).find(|n| !n.is_empty() && SceneKind::parse(n).is_none()) {
                    bail!("escena desconocida en --lista: {bad}");
                }
                args.playlist = Some(list);
            }
            "--en-climax" | "--en-clímax" => args.on_climax = true,
            "--orden" => {
                let name = value("--orden")?;
                args.order = Some(playlist::Order::parse(&name).ok_or_else(|| anyhow::anyhow!("orden desconocido: {name} (usa animo, azar u orden)"))?);
            }
            "--velocidad" => {
                args.speed = Some(value("--velocidad")?.replace(',', ".").parse::<f32>()?.clamp(0.25, 8.0));
            }
            "--animo" | "--ánimo" => {
                let name = value("--animo")?;
                args.mood = Some(Mood::parse(&name).ok_or_else(|| {
                    anyhow::anyhow!("ánimo desconocido: {name} (usa alegre, serena, nostalgica, triste o intensa)")
                })?);
            }
            "--flores" => args.flowers = Some(value("--flores")?.parse::<u32>()?.clamp(1, 3)),
            "--dispositivo" => args.device = Some(value("--dispositivo")?),
            "--semilla" => args.seed = Some(value("--semilla")?.parse()?),
            "--dump" => {
                let spec = value("--dump")?;
                let (secs, size) = spec.split_once(',').unwrap_or((&spec, "100x36"));
                let (w, h) = size.split_once('x').unwrap_or(("100", "36"));
                args.dump = Some((secs.parse()?, w.parse()?, h.parse()?));
            }
            other if other.starts_with('-') => bail!("opción desconocida: {other}\n\n{HELP}"),
            path => args.mode = Some(Mode::File(PathBuf::from(path))),
        }
    }
    Ok(args)
}

fn main() {
    // Los errores se imprimen en una línea, con su causa, y sin traza.
    if let Err(e) = start() {
        eprintln!("Error: {e:#}");
        std::process::exit(1);
    }
}

/// Cómo terminó una sesión de visualización.
#[derive(PartialEq, Eq)]
enum RunEnd {
    Quit,
    /// El usuario pidió el menú, o terminó la canción habiendo venido del menú.
    Menu,
}

/// Opciones de una sesión de visualización.
struct RunOptions {
    fps: u32,
    petals: Option<u32>,
    flowers: u32,
    scene: SceneChoice,
    playlist: playlist::Playlist,
    speed: f32,
    /// Clima fijo; `None` = el que pida la canción.
    mood: Option<Mood>,
    hud: bool,
    cover: bool,
    card: bool,
    transition: transition::Choice,
    /// El cielo sigue la hora: `Some(None)` la del reloj, `Some(Some(h))` una fija.
    clock: Option<Option<f32>>,
    lyrics: bool,
    energy: power::Energy,
    sleep: Option<u32>,
    big_clock: bool,
    filter: filter::Filter,
    rhythm_offset: f32,
    mini: bool,
    /// Al terminar la canción se vuelve al menú en vez de salir.
    from_menu: bool,
}

type Opened = (Box<dyn Session>, u64);

fn open_file(path: &std::path::Path) -> Result<Opened> {
    if !path.is_file() {
        bail!("no existe el archivo: {}", path.display());
    }
    let seed = hash_str(&path.to_string_lossy());
    Ok((Box::new(audio::FileSession::open(path)?), seed))
}

fn open_player(app: spotify::App, device: Option<String>, global: bool) -> Result<Opened> {
    Ok((Box::new(spotify::SpotifySession::open(app, device, global)?), 0x5107))
}

fn open_demo() -> Opened {
    (Box::new(demo::DemoSession::new(75.0)), 0xD3E0)
}

fn start() -> Result<()> {
    let args = parse_args()?;
    if let Some((secs, w, h)) = args.dump {
        print!("{}", dump_frame(secs, w, h, &args));
        return Ok(());
    }

    // Lo guardado en el menú es el punto de partida; la línea de comandos manda sobre eso.
    let mut settings = Settings::load();
    if let Some(scene) = args.scene {
        settings.scene = scene;
    }
    if let Some(list) = &args.playlist {
        settings.playlist = playlist::Playlist::parse(list, settings.playlist.order.key());
    }
    if let Some(order) = args.order {
        settings.playlist.order = order;
    }
    if let Some(f) = args.filter {
        settings.filter = f;
    }
    settings.playlist.on_climax |= args.on_climax;
    if let Some(transition) = args.transition {
        settings.transition = transition;
    }
    settings.clock |= args.clock;
    settings.lyrics |= args.lyrics;
    if args.saver {
        settings.energy = power::Energy::Saver;
    }
    if let Some(flowers) = args.flowers {
        settings.flowers = flowers;
    }
    if let Some(speed) = args.speed {
        settings.speed = speed;
    }
    if args.mood.is_some() {
        settings.mood = args.mood;
    }
    settings.global |= args.global;
    settings.cover |= args.cover;
    settings.card &= args.card;

    // Con fuente en la línea de comandos se abre antes de tomar la terminal: así los
    // errores se leen bien. Sin fuente, se abre el menú.
    let first: Option<Opened> = match &args.mode {
        None => None,
        Some(Mode::Diagnose) => {
            // `--diagnostico --apple-music` diagnostica Apple Music; solo, Spotify.
            let app = if args.music { spotify::App::Music } else { spotify::App::Spotify };
            if cfg!(windows) {
                anyhow::bail!("el diagnóstico es del modo Spotify, que todavía no funciona en Windows");
            }
            diagnose::run(app, args.device.clone());
            return Ok(());
        }
        Some(Mode::File(path)) => Some(open_file(path)?),
        Some(Mode::Spotify) => {
            // Abrir la captura prueba cada método un momento: puede tardar unos segundos.
            eprintln!("Buscando el audio de Spotify…");
            Some(open_player(spotify::App::Spotify, args.device.clone(), settings.global)?)
        }
        Some(Mode::Music) => {
            eprintln!("Buscando el audio de Apple Music…");
            Some(open_player(spotify::App::Music, args.device.clone(), settings.global)?)
        }
        Some(Mode::Demo) => Some(open_demo()),
        Some(Mode::Herbarium) => None,
    };

    let mut terminal = ratatui::init();
    // Captura del mouse: así el scroll llega como evento de mouse (que se ignora) y la
    // terminal deja de traducirlo a flechas. Pegado entre corchetes: arrastrar un archivo
    // al menú llega como un solo evento.
    // Por separado: si una falla (el pegado entre corchetes en consolas antiguas de
    // Windows), la otra se aplica igual.
    let _ = crossterm::execute!(std::io::stdout(), EnableMouseCapture);
    let _ = crossterm::execute!(std::io::stdout(), EnableBracketedPaste);
    // Si el programa entra en pánico, también hay que soltar el mouse antes de salir.
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let _ = crossterm::execute!(std::io::stdout(), DisableMouseCapture, DisableBracketedPaste);
        previous(info);
    }));
    let result = if matches!(args.mode, Some(Mode::Herbarium)) {
        herbarium::view(&mut terminal, ColorMode::detect())
    } else {
        launch(&mut terminal, &args, &mut settings, first)
    };
    let _ = crossterm::execute!(std::io::stdout(), DisableMouseCapture, DisableBracketedPaste);
    ratatui::restore();
    result
}

/// Ciclo menú → visualización → menú. Con `first`, la primera vuelta se salta el menú.
fn launch(
    terminal: &mut DefaultTerminal,
    args: &Args,
    settings: &mut Settings,
    mut first: Option<Opened>,
) -> Result<()> {
    let mode = ColorMode::detect();
    let mut error: Option<String> = None;
    loop {
        let from_menu = first.is_none();
        let opened = match first.take() {
            Some(opened) => opened,
            None => {
                match menu::run(terminal, settings, mode, error.take())? {
                    MenuResult::Quit => return Ok(()),
                    MenuResult::Herbarium => {
                        herbarium::view(terminal, mode)?;
                        continue;
                    }
                    MenuResult::Start => {}
                }
                settings.save();
                let attempt = match settings.source {
                    Source::Demo => Ok(open_demo()),
                    Source::File if settings.file.trim().is_empty() => {
                        Err(anyhow::anyhow!("falta la ruta del archivo"))
                    }
                    Source::File => open_file(std::path::Path::new(&settings.file)),
                    Source::Spotify => {
                        menu::draw_notice(terminal, "Buscando el audio de Spotify…", mode)?;
                        open_player(spotify::App::Spotify, args.device.clone(), settings.global)
                    }
                    Source::Music => {
                        menu::draw_notice(terminal, "Buscando el audio de Apple Music…", mode)?;
                        open_player(spotify::App::Music, args.device.clone(), settings.global)
                    }
                };
                match attempt {
                    Ok(opened) => opened,
                    // El error se muestra dentro del menú, sin salir del programa.
                    Err(e) => {
                        error = Some(format!("{e:#}"));
                        continue;
                    }
                }
            }
        };
        let options = RunOptions {
            fps: if args.mini { args.fps.min(30) } else { args.fps },
            petals: args.petals,
            flowers: if args.mini && args.flowers.is_none() { 1 } else { settings.flowers },
            scene: settings.scene,
            playlist: settings.playlist.clone(),
            speed: settings.speed,
            mood: settings.mood,
            hud: args.hud,
            cover: settings.cover,
            card: settings.card,
            transition: settings.transition,
            clock: settings.clock.then_some(args.hour),
            lyrics: settings.lyrics,
            energy: settings.energy,
            sleep: args.sleep,
            big_clock: args.big_clock,
            filter: settings.filter,
            rhythm_offset: settings.rhythm_offset_ms as f32 / 1000.0,
            mini: args.mini,
            from_menu,
        };
        let (session, seed) = opened;
        if run(terminal, session, seed, &options)? == RunEnd::Quit {
            return Ok(());
        }
    }
}

fn hash_str(s: &str) -> u64 {
    // FNV-1a: la misma canción da siempre la misma planta.
    s.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ b as u64).wrapping_mul(0x0100_0000_01b3))
}

fn run(
    terminal: &mut DefaultTerminal,
    mut session: Box<dyn Session>,
    seed: u64,
    args: &RunOptions,
) -> Result<RunEnd> {
    let mode = ColorMode::detect();
    let battery = power::Battery::watch();
    let mut steady = steady::Steady::default();
    // Para el panel de detalles: los FPS de ahora y cuánto de la pantalla cambia (promedio).
    let mut fps_now = args.fps;
    let mut sleep = args.sleep.map(sleep::Sleep::new);
    let mut changed_avg = 0.0f32;
    // Segundos seguidos sin reproducir: en pausa larga se dibuja más lento.
    let mut paused_for = 0.0f32;
    let mut stage = Stage::new(seed, Garden::new(seed, args.flowers, args.petals));
    stage.force_mood(args.mood);
    let mut cover: Option<palette::Cover> = None;
    let mut show_cover = args.cover;
    // Tarjeta de canción: segundos desde que empezó la canción actual.
    let mut show_card = args.card;
    // Letras: se piden al cambiar de canción; `wanted` es la que se espera.
    let lyric_fetcher = lyrics::Fetcher::new();
    let mut show_lyrics = args.lyrics;
    // Karaoke: la letra en grande al centro (necesita las letras encendidas).
    let mut karaoke = false;
    // Reloj grande: pedido con `o` (o `--reloj`); además aparece solo tras un rato en pausa.
    let mut big_clock = args.big_clock;
    // Filtro de imagen (tecla `i`), y un reloj propio para lo poco que se mueve en él.
    let mut image_filter = args.filter;
    let filter_clock = Instant::now();
    // Cartelera de escenas (tecla `/`) y sus lienzos de trabajo.
    let mut gallery: Option<gallery::Gallery> = None;
    // Minijuego de ritmo (tecla `j`), con los récords de cada canción.
    let mut game: Option<rhythm::Rhythm> = None;
    let mut scores = rhythm::Scores::load();
    let mut rhythm_offset = args.rhythm_offset;
    let (mut gallery_hero, mut gallery_thumb) = (Canvas::new(1, 1), Canvas::new(1, 1));
    let mut lyric_wanted: Option<lyrics::Request> = None;
    let mut lyric_text: Option<lyrics::Lyrics> = None;
    // Al encenderlas con `l` se avisa si la canción no tiene letra.
    let mut lyric_tell = false;
    let mut card_clock: Option<f32> = Some(0.0);
    // Escena: fija, o la que pida el ánimo de la canción. En automático se elige una vez
    // por canción, cuando el análisis ya es fiable.
    let mut choice = args.scene;
    let mut playlist = args.playlist.clone();
    let mut active = match choice {
        SceneChoice::Auto => playlist.pick(args.mood.unwrap_or(Mood::Happy), 0, None, 0),
        SceneChoice::Fixed(kind) => kind,
    };
    // En automática: ya se eligió alguna vez (para "en orden" y "al azar", que miran la anterior).
    let mut auto_started = false;
    // Canción para la que ya se eligió escena en automática ("al azar" y "en orden" eligen
    // apenas empieza la canción: no esperan a conocer el ánimo).
    let mut auto_track: Option<(String, String)> = None;
    // Para cambiar en el clímax: segundos con la misma escena, y cuántos cambios van.
    let (mut same_scene_for, mut shown, mut climax_turns) = (0.0f32, active, 0u32);
    let mut chosen_for_track = false;
    // Cambio de escena: la anterior sigue viva y se funde con la nueva (escena, avance,
    // duración en segundos).
    let mut scene_fade: Option<(SceneKind, transition::Transition)> = None;
    let mut before = Canvas::new(0, 0);
    // Cambio de canción: el último cuadro de la anterior se disuelve en la nueva.
    let mut song_fade: Option<(Canvas, transition::Transition)> = None;
    // Estilo de transición de la canción que suena: también lo usa el cambio de escena.
    let mut track_style = transition::Style::Fade;
    let mut tracks_seen = 0u32;
    let mut drop_moment = moment::DropMoment::default();
    let mut portrait = Canvas::new(0, 0);
    let mut idle = idle::Idle::default();
    let mut idle_canvas = Canvas::new(0, 0);
    // Panel de análisis y correcciones de ánimo guardadas por canción.
    let mut show_analysis = false;
    // Grabación de GIF en curso, y el guardado en segundo plano de la anterior.
    let mut recording: Option<postcard::Recording> = None;
    let mut gif_job: Option<std::sync::mpsc::Receiver<Result<std::path::PathBuf>>> = None;
    // Fondo de pantalla 4K que se está guardando (tecla `w`).
    let mut wallpaper_job: Option<std::sync::mpsc::Receiver<Result<std::path::PathBuf>>> = None;
    let mut corrections = tuning::Corrections::load();
    let mut favorites = favorites::Favorites::load();
    let mut pins = pins::Pins::load();
    let mut applied_mood = args.mood;
    let mut palette = Palette::default();
    let mut target_palette = palette;
    let mut canvas = Canvas::new(1, 1);
    let mut show_hud = args.hud;
    let mut timeline = ui::Timeline::new();
    // Para el herbario: qué canción suena, cuánto de ella se escuchó y qué se entendió.
    let mut current = session.track().clone();
    let mut listened = 0.0f32;
    let mut song = features::Song::default();
    let mut notice: Option<(String, Instant)> = Some(("? para ver los atajos".to_string(), Instant::now()));
    // Panel de atajos (tecla `?`).
    let mut show_help = false;
    let mut last = Instant::now();
    let mut next_frame = Instant::now();
    // Al terminar el archivo, la planta queda unos segundos antes de salir.
    let mut outro: Option<f32> = None;

    loop {
        // Teclado: se atiende sin bloquear.
        while event::poll(Duration::ZERO)? {
            let event = event::read()?;
            // Un click en la escena: cada una responde a su manera.
            if let Event::Mouse(mouse) = &event {
                if mouse.kind == MouseEventKind::Down(MouseButton::Left) && (mouse.row as usize) < canvas.h && canvas.w > 0 {
                    let x = (mouse.column as f32 + 0.5) / canvas.w as f32;
                    let y = (mouse.row as f32 + 0.5) / canvas.h as f32;
                    stage.poke(active, x, y);
                }
                continue;
            }
            if let Event::Key(key) = event {
                // En Windows llegan también los eventos de soltar la tecla: se ignoran, o
                // cada tecla contaría dos veces.
                if key.kind != KeyEventKind::Press {
                    continue;
                }
                // Con la cartelera abierta, las teclas son para ella (ahí se escribe para buscar).
                if let Some(g) = gallery.as_mut() {
                    match g.key(key) {
                        gallery::Action::Stay => {}
                        gallery::Action::Close => gallery = None,
                        gallery::Action::Choose(pick) => {
                            gallery = None;
                            choice = pick;
                            chosen_for_track = false;
                            auto_track = None;
                            if let SceneChoice::Fixed(kind) = pick
                                && kind != active
                            {
                                scene_fade = Some((active, transition::Transition::quick(transition::Style::Fade, 0.6)));
                                active = kind;
                            }
                            notice = Some((format!("escena: {}", pick.name()), Instant::now()));
                        }
                    }
                    continue;
                }
                // Con la ayuda abierta, ? o Esc la cierran.
                if show_help && matches!(key.code, KeyCode::Esc | KeyCode::Char('?')) {
                    show_help = false;
                    continue;
                }
                // Jugando: las flechas son los carriles, Esc sale del juego, [ ] la sincronía,
                // c calibra (y mientras tanto, espacio o una flecha marcan el compás).
                if let Some(g) = game.as_mut() {
                    let late = if session.playing() { last.elapsed().as_secs_f32() } else { 0.0 };
                    if g.calibrating() {
                        if rhythm::lane_of(key.code).is_some() || key.code == KeyCode::Char(' ') {
                            if let Some(offset) = g.tap(g.time + late) {
                                rhythm_offset = offset;
                                let mut saved = Settings::load();
                                saved.rhythm_offset_ms = (offset * 1000.0).round() as i32;
                                saved.save();
                            }
                            continue;
                        }
                        if matches!(key.code, KeyCode::Esc | KeyCode::Char('c')) {
                            g.toggle_calibration();
                            continue;
                        }
                    }
                    if key.code == KeyCode::Char('c') && !key.modifiers.contains(KeyModifiers::CONTROL) {
                        g.toggle_calibration();
                        continue;
                    }
                    if let Some(lane) = rhythm::lane_of(key.code) {
                        g.press(lane, g.time + late);
                        continue;
                    }
                    match key.code {
                        KeyCode::Esc => {
                            game = None;
                            notice = Some(("minijuego: fuera".to_string(), Instant::now()));
                            continue;
                        }
                        KeyCode::Char('[') | KeyCode::Char(']') => {
                            let step = if key.code == KeyCode::Char(']') { 0.01 } else { -0.01 };
                            rhythm_offset = (rhythm_offset + step).clamp(-0.4, 0.4);
                            g.offset = rhythm_offset;
                            let mut saved = Settings::load();
                            saved.rhythm_offset_ms = (rhythm_offset * 1000.0).round() as i32;
                            saved.save();
                            continue;
                        }
                        _ => {}
                    }
                }
                match key.code {
                    KeyCode::Char('q') | KeyCode::Esc => {
                        finish_gif(recording.take(), gif_job.take().into_iter().chain(wallpaper_job.take()));
                        return Ok(RunEnd::Quit);
                    }
                    KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                        return Ok(RunEnd::Quit);
                    }
                    KeyCode::Char('m') => {
                        finish_gif(recording.take(), gif_job.take().into_iter().chain(wallpaper_job.take()));
                        return Ok(RunEnd::Menu);
                    }
                    KeyCode::Char(' ') => session.toggle_pause(),
                    // Con la captura del mouse activa, el scroll ya no llega como flechas.
                    KeyCode::Right => session.seek(SEEK_STEP),
                    KeyCode::Left => session.seek(-SEEK_STEP),
                    // Volumen en + y −, no en las flechas: en pantalla completa la terminal
                    // convierte el scroll del trackpad en flechas y el volumen se volvía loco.
                    KeyCode::Char('+') | KeyCode::Char('=') => session.change_volume(1),
                    KeyCode::Char('-') | KeyCode::Char('_') => session.change_volume(-1),
                    KeyCode::Char('h') => show_hud = !show_hud,
                    KeyCode::Char('c') => show_cover = !show_cover,
                    KeyCode::Char('i') => {
                        image_filter = image_filter.step(1);
                        let mut saved = Settings::load();
                        saved.filter = image_filter;
                        saved.save();
                        notice = Some((format!("filtro: {}", image_filter.name()), Instant::now()));
                    }
                    KeyCode::Char('o') => {
                        big_clock = !big_clock;
                        let text = if big_clock { "reloj: encendido" } else { "reloj: apagado" };
                        notice = Some((text.to_string(), Instant::now()));
                    }
                    KeyCode::Char('z') => {
                        sleep = sleep::Sleep::next(sleep.as_ref()).map(sleep::Sleep::new);
                        let text = match &sleep {
                            Some(s) => format!("☾ a dormir en {} min: al final baja el volumen y pausa", s.minutes_left()),
                            None => "temporizador apagado".to_string(),
                        };
                        notice = Some((text, Instant::now()));
                    }
                    KeyCode::Char('a') | KeyCode::Char('r') => {
                        let sent = if key.code == KeyCode::Char('a') { session.toggle_shuffle() } else { session.toggle_repeat() };
                        if !sent {
                            notice = Some(("aleatorio y repetir son para Spotify y Apple Music".to_string(), Instant::now()));
                        }
                    }
                    KeyCode::Char('k') => {
                        karaoke = !karaoke;
                        let text = if !karaoke {
                            "karaoke: apagado"
                        } else if show_lyrics {
                            "karaoke: encendido"
                        } else {
                            // Sin letras no hay karaoke: se encienden también.
                            show_lyrics = true;
                            lyric_wanted = None;
                            lyric_tell = true;
                            "karaoke: encendido · buscando la letra…"
                        };
                        notice = Some((text.to_string(), Instant::now()));
                    }
                    KeyCode::Char('l') => {
                        show_lyrics = !show_lyrics;
                        lyric_wanted = None;
                        lyric_text = None;
                        let text = if !show_lyrics {
                            "letras: apagadas"
                        } else if current.known {
                            lyric_tell = true;
                            "letras: buscando…"
                        } else {
                            "letras: encendidas (aparecen con la próxima canción)"
                        };
                        notice = Some((text.to_string(), Instant::now()));
                    }
                    KeyCode::Char('t') => {
                        show_card = !show_card;
                        let text = if show_card { "tarjeta de canción: encendida" } else { "tarjeta de canción: apagada" };
                        notice = Some((text.to_string(), Instant::now()));
                    }
                    KeyCode::Char('?') => show_help = true,
                    KeyCode::Char('/') => gallery = Some(gallery::Gallery::new(choice)),
                    KeyCode::Char('j') => {
                        game = Some(rhythm::Rhythm::new(tracks_seen.wrapping_mul(7919) ^ 0x51DE, rhythm_offset));
                        notice = Some(("minijuego: ← ↓ ↑ → cuando la flecha llega a la línea · c calibra · Esc sale".to_string(), Instant::now()));
                    }
                    KeyCode::Char('e') => {
                        choice = choice.next();
                        chosen_for_track = false;
                        auto_track = None;
                        if let SceneChoice::Fixed(kind) = choice
                            && kind != active
                        {
                            scene_fade = Some((active, transition::Transition::quick(transition::Style::Fade, 0.6)));
                            active = kind;
                        }
                        let hint = match choice {
                            SceneChoice::Fixed(kind) if !playlist.contains(kind) => " · x la agrega a la lista de la automática",
                            _ => "",
                        };
                        notice = Some((format!("escena: {}{hint}", choice.name()), Instant::now()));
                    }
                    // Fija la escena que se ve para esta canción (o la suelta).
                    KeyCode::Char('E') => {
                        let text = if current.title.trim().is_empty() {
                            "esta canción no tiene título: no se puede fijar su escena".to_string()
                        } else {
                            let now = pins.toggle(&current.artist, &current.title, active);
                            let later = if choice == SceneChoice::Auto { "" } else { " (en automática)" };
                            match (now, pins.save()) {
                                (_, Err(e)) => format!("no se pudo guardar: {e}"),
                                (Some(kind), Ok(())) => format!("📌 esta canción saldrá siempre en {}{later}", kind.name()),
                                (None, Ok(())) => "esta canción ya no tiene escena fija".to_string(),
                            }
                        };
                        notice = Some((text, Instant::now()));
                    }
                    // Saca la escena de la lista de la automática (o la agrega, si no estaba).
                    KeyCode::Char('x') => {
                        let was_in = playlist.contains(active);
                        let inside = playlist.toggle(active);
                        let text = if was_in && inside {
                            format!("{} es la única escena de la lista", active.name())
                        } else if inside {
                            format!("+ {} entró a la lista ({} escenas) · m para editarla", active.name(), playlist.len())
                        } else {
                            format!("− {} salió de la lista (quedan {}) · x la devuelve", active.name(), playlist.len())
                        };
                        if was_in != inside {
                            let mut saved = Settings::load();
                            saved.playlist = playlist.clone();
                            saved.save();
                        }
                        // En automática se cambia de inmediato a otra de la lista.
                        if choice == SceneChoice::Auto && !inside {
                            chosen_for_track = false;
                            auto_track = None;
                        }
                        notice = Some((text, Instant::now()));
                    }
                    KeyCode::Char('g') => {
                        let text = if let Some(rec) = recording.take() {
                            gif_job = Some(rec.finish());
                            "guardando el GIF…".to_string()
                        } else if gif_job.is_some() {
                            "todavía se está guardando el GIF anterior".to_string()
                        } else {
                            recording = Some(postcard::Recording::new(&current.artist, &current.title));
                            format!("● grabando GIF ({:.0} s) · g para cortar antes", postcard::GIF_SECONDS)
                        };
                        notice = Some((text, Instant::now()));
                    }
                    KeyCode::Char('v') => {
                        let text = if recording.is_some() || gif_job.is_some() {
                            "ya hay una grabación en curso".to_string()
                        } else {
                            let caption = postcard::Caption::new(cover.as_ref(), &palette);
                            let rec = postcard::Recording::vertical(&current.artist, &current.title, caption, session.clip());
                            let text = if rec.is_video() {
                                let sound = if session.clip().is_some() { "con sonido" } else { "sin sonido" };
                                format!("● grabando video vertical {sound} ({:.0} s) · g para cortar antes", postcard::GIF_SECONDS)
                            } else {
                                format!("● grabando GIF vertical ({:.0} s) · instala ffmpeg para MP4 con sonido", postcard::GIF_SECONDS)
                            };
                            recording = Some(rec);
                            text
                        };
                        notice = Some((text, Instant::now()));
                    }
                    KeyCode::Char('d') => show_analysis = !show_analysis,
                    // Con el panel abierto, los números corrigen el ánimo de esta canción.
                    KeyCode::Char(digit @ '0'..='5') if show_analysis => {
                        let mood = Mood::ALL.get((digit as usize).wrapping_sub('1' as usize)).copied();
                        corrections.set(&current, mood, &song);
                        chosen_for_track = false;
                        let text = match mood {
                            Some(m) => format!("ánimo de esta canción: {}", m.name()),
                            None => "ánimo de esta canción: automático".to_string(),
                        };
                        notice = Some((text, Instant::now()));
                    }
                    KeyCode::Char('f') => {
                        let text = if current.title.trim().is_empty() {
                            "esta canción no tiene título: no se puede marcar".to_string()
                        } else {
                            let on = favorites.toggle(&current.artist, &current.title);
                            match (on, favorites.save()) {
                                (_, Err(e)) => format!("no se pudo guardar la favorita: {e}"),
                                (true, Ok(())) => "★ marcada como favorita".to_string(),
                                (false, Ok(())) => "ya no es favorita".to_string(),
                            }
                        };
                        notice = Some((text, Instant::now()));
                    }
                    KeyCode::Char('n') => session.skip(1),
                    KeyCode::Char('p') => session.skip(-1),
                    KeyCode::Char('w') if wallpaper_job.is_none() => {
                        // La escena que se ve, en un lienzo grande y sin textos encima.
                        let mut big = Canvas::new(postcard::WALLPAPER.0, postcard::WALLPAPER.1);
                        stage.draw(active, &mut big, &palette);
                        image_filter.apply(&mut big, filter_clock.elapsed().as_secs_f32());
                        wallpaper_job = Some(postcard::wallpaper(big, &current.artist, &current.title));
                        notice = Some(("pintando el fondo de pantalla 4K…".to_string(), Instant::now()));
                    }
                    KeyCode::Char('s') => {
                        // Con letras (y sin karaoke, que ya queda dibujado), la línea va de subtítulo.
                        let quote = lyric_text.as_ref().filter(|_| show_lyrics && !karaoke).and_then(|l| {
                            l.index_at(session.position().as_secs_f32() + 0.25).map(|i| l.lines[i].text.clone())
                        });
                        let text = match postcard::save(&canvas, &current.artist, &current.title, quote.as_deref()) {
                            Ok(_) => format!("postal guardada en {}", paths::pictures_label()),
                            Err(e) => format!("no se pudo guardar la postal: {e:#}"),
                        };
                        notice = Some((text, Instant::now()));
                    }
                    _ => {}
                }
            }
        }

        let now = Instant::now();
        let dt = now.duration_since(last).as_secs_f32().clamp(0.0005, 0.1);
        last = now;

        // Datos de audio: llegan del hilo de análisis por el canal.
        let tick = session.tick(dt);
        if let Some(text) = tick.notice.clone() {
            notice = Some((text, Instant::now()));
        }
        if let Some(p) = tick.palette {
            target_palette = p;
            cover = tick.cover;
            stage.set_cover(cover.clone());
        }
        if tick.new_track {
            if collect(&current, listened, &song, &stage.garden, &target_palette) {
                notice = Some((format!("✿ \"{}\" quedó en tu herbario", current.title), Instant::now()));
            }
            listened = 0.0;
            tracks_seen += 1;
            // El último cuadro de la canción anterior se funde con la nueva.
            if tracks_seen > 1 {
                let salt = SceneKind::salt(&session.track().artist, &session.track().title);
                track_style = args.transition.pick(tracks_seen, salt);
                song_fade = Some((canvas.clone(), transition::Transition::new(track_style, salt as u32 ^ tracks_seen)));
            }
            stage.new_track();
            timeline.reset();
            chosen_for_track = false;
        }
        if session.playing() {
            listened += dt;
        }
        song = tick.bands.song;
        if session.track().title != current.title || session.track().artist != current.artist {
            current = session.track().clone();
            card_clock = Some(0.0);
            chosen_for_track = false;
            lyric_wanted = None;
            lyric_text = None;
        }
        if show_lyrics && current.known && lyric_wanted.is_none() {
            let req = lyrics::Request {
                artist: current.artist.clone(),
                title: current.title.clone(),
                duration: current.duration.map(|d| d.as_secs_f32()),
            };
            lyric_fetcher.request(req.clone());
            lyric_wanted = Some(req);
        }
        if let Some((req, found)) = lyric_fetcher.poll()
            && lyric_wanted.as_ref() == Some(&req)
        {
            if lyric_tell && found.is_none() {
                notice = Some(("esta canción no tiene letra sincronizada en LRCLIB".to_string(), Instant::now()));
            }
            lyric_tell = false;
            lyric_text = found;
        }
        palette = palette.mix(&target_palette, 1.0 - (-dt * 2.5).exp());

        // Ánimo en uso: el de `--animo`, si no la corrección guardada, si no el del análisis.
        let wanted_mood = args.mood.or_else(|| corrections.get(&current));
        if wanted_mood != applied_mood {
            applied_mood = wanted_mood;
            stage.force_mood(wanted_mood);
        }
        let heard_mood = Mood::nearest(song.valence, song.arousal);
        let mood_now = wanted_mood.unwrap_or(heard_mood);
        // Una canción con escena fijada (tecla `E`) sale siempre con esa, sin esperar el ánimo.
        let pinned = pins.get(&current.artist, &current.title);
        let ready = if playlist.needs_mood() && pinned.is_none() {
            !chosen_for_track && (wanted_mood.is_some() || song.settled >= 0.95)
        } else {
            auto_track.as_ref().is_none_or(|(artist, title)| *artist != current.artist || *title != current.title)
        };
        if choice == SceneChoice::Auto && ready {
            chosen_for_track = true;
            auto_track = Some((current.artist.clone(), current.title.clone()));
            let salt = SceneKind::salt(&current.artist, &current.title);
            let target = pinned.unwrap_or_else(|| playlist.pick(mood_now, salt, auto_started.then_some(active), tracks_seen));
            auto_started = true;
            if target != active {
                // En la primera canción no hay nada que fundir: se cambia de inmediato.
                let first = tracks_seen <= 1 && session.position().as_secs_f32() < 1.5;
                if !first {
                    scene_fade = Some((active, transition::Transition::new(track_style, tracks_seen.wrapping_mul(7919))));
                }
                active = target;
            }
        }
        // En el clímax, salta a otra escena de la lista (con la opción encendida, sin escena
        // fijada, y con al menos 40 s desde el último cambio para que no se vuelva loco).
        if active != shown {
            shown = active;
            same_scene_for = 0.0;
        }
        same_scene_for += dt;
        if choice == SceneChoice::Auto
            && playlist.on_climax
            && pinned.is_none()
            && tick.bands.climax
            && session.playing()
            && scene_fade.is_none()
            && same_scene_for > 40.0
            && session.position().as_secs_f32() > 25.0
        {
            climax_turns += 1;
            if let Some(next) = playlist.next_for_climax(mood_now, active, tracks_seen.wrapping_mul(97).wrapping_add(climax_turns)) {
                scene_fade = Some((active, transition::Transition::new(track_style, climax_turns.wrapping_mul(7919))));
                active = next;
            }
        }
        if let Some((_, tr)) = &mut scene_fade
            && !tr.advance(dt)
        {
            scene_fade = None;
        }
        if let Some((_, tr)) = &mut song_fade
            && !tr.advance(dt)
        {
            song_fade = None;
        }
        // El drop: se sabe cuándo viene el próximo clímax si la canción está pre-analizada.
        let position = session.position().as_secs_f32();
        let next_climax = session.song_map().and_then(|m| m.climaxes.iter().copied().find(|&c| c > position)).map(|c| c - position);
        drop_moment.update(dt, next_climax, tick.bands.climax, session.playing());

        if session.finished() {
            let t = outro.get_or_insert(0.0);
            *t += dt;
            // Si hay un GIF grabándose o guardándose, se espera a que termine.
            if *t > 4.0 && recording.is_none() && gif_job.is_none() {
                collect(&current, listened, &song, &stage.garden, &target_palette);
                return Ok(if args.from_menu { RunEnd::Menu } else { RunEnd::Quit });
            }
        }

        let song_len = session.track().duration.map(|d| d.as_secs_f32()).unwrap_or(210.0);
        let size = terminal.size()?;
        let hud_rows = ui::rows(show_hud, size.height).min(if args.mini { 1 } else { 3 });
        canvas.resize(size.width as usize, (size.height - hud_rows) as usize);

        // Barra de reproducción: la canción entera si ya se pre-analizó; si no, lo que suena.
        if !timeline.is_complete() && let Some(map) = session.song_map() {
            timeline.load_map(map, song_len);
        }
        if session.playing() && let Some(p) = session.progress() {
            timeline.record(p, tick.bands.intensity, tick.bands.climax);
        }

        // Las dos escenas avanzan siempre: al cambiar con `e`, la otra ya va al día.
        // `--velocidad` adelanta el reloj de las escenas respecto a la canción.
        let frame = Frame {
            dt: dt * drop_moment.time_scale(),
            bands: &tick.bands,
            progress: session.progress().map(|p| (p * args.speed).min(1.0)),
            song_len: song_len / args.speed,
            playing: session.playing(),
        };
        // Temporizador para dormir: baja el volumen, la escena se hace de noche y al final pausa.
        if let Some(s) = &mut sleep {
            match s.tick(dt, session.volume()) {
                sleep::Action::Nothing => {}
                sleep::Action::SetVolume(v) => {
                    session.set_volume(v);
                }
                sleep::Action::Stop(volume) => {
                    if session.playing() {
                        session.toggle_pause();
                    }
                    if let Some(v) = volume {
                        session.set_volume(v);
                    }
                    notice = Some(("☾ buenas noches".to_string(), Instant::now()));
                }
            }
        }
        if sleep.as_ref().is_some_and(|s| s.minutes_left() == 0) {
            sleep = None;
        }
        let sleep_sky = sleep.as_ref().and_then(sleep::Sleep::sky_hour);
        stage.set_clock(sleep_sky.or(args.clock.map(|fixed| fixed.unwrap_or_else(paths::hour_now))));
        if let Some(g) = game.as_mut() {
            g.follow(&current.artist, &current.title, &mut scores);
            g.update(dt, &tick.bands, session.playing());
        }
        stage.update(&frame, canvas.w, canvas.h);
        stage.draw(active, &mut canvas, &palette);
        if let Some((from, tr)) = &scene_fade {
            before.resize(canvas.w, canvas.h);
            stage.draw(*from, &mut before, &palette);
            tr.apply(&mut canvas, &before, &palette);
        }
        if let Some((old, tr)) = &song_fade {
            tr.apply(&mut canvas, old, &palette);
        }
        drop_moment.apply(&mut canvas, palette.accent.mix(color::Rgb::WHITE, 0.6));
        // Sin música por un rato: la pantalla de espera.
        idle.update(dt, session.playing());
        if idle.level() > 0.0 {
            idle_canvas.resize(canvas.w, canvas.h);
            idle.draw(&mut idle_canvas, &palette);
            idle_canvas.crossfade(&canvas, plant::smoothstep(0.0, 1.0, idle.level()));
            std::mem::swap(&mut canvas, &mut idle_canvas);
        }
        if show_cover && let Some(cover) = &cover {
            cover.draw(&mut canvas, render::SOIL_ROWS * 2 + 8, palette.accent);
        }
        // El filtro va antes de grabar (los GIF salen como se ve) y antes de los textos.
        image_filter.apply(&mut canvas, filter_clock.elapsed().as_secs_f32());
        // La letra que suena ahora (un poco adelantada: se lee antes de cantarse).
        let lyric_now = lyric_text.as_ref().filter(|_| show_lyrics && !args.mini).map(|l| {
            let t = session.position().as_secs_f32() + 0.25;
            let next = |i: usize| l.lines.get(i).map(|x| x.text.as_str()).unwrap_or("");
            match l.index_at(t) {
                Some(i) => (next(i), next(i + 1), l.line_progress(i, t)),
                // Antes de la primera línea, solo se anuncia la que viene.
                None => ("", next(0), 0.0),
            }
        });
        // El GIF vertical se dibuja aparte, en su propio lienzo de 9:16.
        let vertical = recording.as_ref().is_some_and(postcard::Recording::is_vertical);
        if vertical {
            portrait.resize(postcard::VERTICAL.0, postcard::VERTICAL.1);
            stage.draw(active, &mut portrait, &palette);
            drop_moment.apply(&mut portrait, palette.accent.mix(color::Rgb::WHITE, 0.6));
            image_filter.apply(&mut portrait, filter_clock.elapsed().as_secs_f32());
        }
        let shot = if vertical { &portrait } else { &canvas };
        // Con letras encendidas, el GIF lleva la línea que suena como subtítulo.
        let quote = lyric_now.map(|(line, _, _)| line).filter(|l| !l.is_empty());
        if recording.as_mut().is_some_and(|rec| rec.capture(shot, dt, quote)) {
            gif_job = recording.take().map(postcard::Recording::finish);
            notice = Some(("guardando el GIF…".to_string(), Instant::now()));
        }
        // El minijuego va encima de la escena (después de grabar: los GIF quedan limpios).
        if let Some(g) = &game {
            g.draw(&mut canvas, &palette);
        }
        let game_waiting = song.bpm <= 0.0 || song.tempo_confidence <= 0.15;
        // Tarjeta de canción (después de grabar: los GIF quedan limpios).
        card_clock = card_clock.map(|t| t + dt).filter(|t| *t < ui::CARD_SECONDS);
        let card_alpha = if show_card && !args.mini { card_clock.map(ui::card_alpha).unwrap_or(0.0) } else { 0.0 };
        // Karaoke: la línea actual en grande al centro; la siguiente va debajo, chica.
        // Reloj grande: si está, va en vez del karaoke (en pausa no hay nada que cantar).
        let clock_below = if big_clock || paused_for > bigclock::AFTER_PAUSE {
            use chrono::Timelike;
            let now = chrono::Local::now();
            let face = bigclock::text(now.hour(), now.minute(), now.nanosecond() < 500_000_000);
            bigclock::draw(&mut canvas, &face, &palette)
        } else {
            None
        };
        let karaoke_below = match lyric_now {
            Some((current_line, _, progress)) if karaoke && game.is_none() && clock_below.is_none() && !current_line.is_empty() => karaoke::draw(&mut canvas, current_line, progress, &palette),
            _ => None,
        };
        if let Some((current_line, next_line, _)) = lyric_now
            && karaoke_below.is_none()
            && !(current_line.is_empty() && next_line.is_empty())
            && let Some((top, bottom)) = ui::lyrics_band(canvas.h as u16, active.lyrics_on_top())
        {
            canvas.shade(top as usize * 2, bottom as usize * 2 + 2, 0.65);
        }
        if card_alpha > 0.0
            && let Some((top, bottom)) = ui::card_band(canvas.h as u16)
        {
            canvas.shade(top as usize * 2, bottom as usize * 2 + 2, 0.6 * card_alpha);
        }
        if let Some(result) = wallpaper_job.as_ref().and_then(|job| job.try_recv().ok()) {
            wallpaper_job = None;
            let text = match result {
                Ok(_) => format!("fondo de pantalla 4K guardado en {}", paths::pictures_label()),
                Err(e) => format!("no se pudo guardar el fondo: {e:#}"),
            };
            notice = Some((text, Instant::now()));
        }
        if let Some(result) = gif_job.as_ref().and_then(|job| job.try_recv().ok()) {
            gif_job = None;
            let text = match result {
                Ok(path) if path.extension().is_some_and(|e| e == "mp4") => format!("video guardado en {}", paths::pictures_label()),
                Ok(_) => format!("GIF guardado en {}", paths::pictures_label()),
                Err(e) => format!("no se pudo guardar la grabación: {e:#}"),
            };
            notice = Some((text, Instant::now()));
        }

        terminal.draw(|frame| {
            let area = frame.area();
            if let Some(g) = &gallery {
                let time = filter_clock.elapsed().as_secs_f32();
                g.draw(frame.buffer_mut(), area, &stage, active, &playlist, image_filter, time, &palette, mode, &mut gallery_hero, &mut gallery_thumb);
            } else {
                let plant_area = Rect { height: area.height - hud_rows.min(area.height), ..area };
                canvas.render(frame.buffer_mut(), plant_area, mode);
                if card_alpha > 0.0 {
                    let card = ui::Card { title: &current.title, artist: &current.artist, alpha: card_alpha, pal: &palette, mode };
                    ui::draw_card(frame.buffer_mut(), plant_area, &card);
                }
                if let Some(row) = clock_below {
                    let date = summary::pretty_date(&paths::today());
                    ui::draw_centered_dim(frame.buffer_mut(), plant_area, row, &date, mode);
                    if !session.playing() {
                        ui::draw_centered_dim(frame.buffer_mut(), plant_area, row + 1, "en pausa", mode);
                    }
                } else if let (Some(row), Some((_, next_line, _))) = (karaoke_below, lyric_now) {
                    ui::draw_centered_dim(frame.buffer_mut(), plant_area, row, next_line, mode);
                } else if let Some(g) = &game {
                    g.draw_text(frame.buffer_mut(), plant_area, &palette, mode, game_waiting);
                } else if let Some((current_line, next_line, progress)) = lyric_now {
                    let line = ui::LyricsLine { top: active.lyrics_on_top(), current: current_line, next: next_line, progress, pal: &palette, mode };
                    ui::draw_lyrics(frame.buffer_mut(), plant_area, &line);
                }
                if hud_rows > 0 {
                    let hud_area = Rect { y: area.bottom() - hud_rows, height: hud_rows, ..area };
                    let hud = ui::Hud {
                        session: session.as_ref(),
                        pal: &palette,
                        mode,
                        timeline: &timeline,
                        bands: &tick.bands,
                        scene: active,
                        auto_scene: choice == SceneChoice::Auto,
                        favorite: favorites.contains(&session.track().artist, &session.track().title),
                        sleep: sleep.as_ref().map(sleep::Sleep::minutes_left),
                        notice: notice.as_ref().filter(|(_, at)| at.elapsed() < Duration::from_secs(5)).map(|(t, _)| t.as_str()),
                    };
                    ui::draw(frame.buffer_mut(), hud_area, &hud);
                }
                if show_analysis {
                    let origin = if args.mood.is_some() {
                        "fijo"
                    } else if wanted_mood.is_some() {
                        "corregido"
                    } else {
                        "auto"
                    };
                    let analysis = ui::Analysis {
                        song: &song,
                        mood: mood_now,
                        origin,
                        moment: stage.moment(),
                        source: session.label(),
                        warning: session.warning().map(|w| w.detail),
                        perf: format!(
                            "{fps_now} FPS · cambia {:.0}% · {}",
                            changed_avg * 100.0,
                            if battery.on_battery() { "con batería" } else { "enchufado" }
                        ),
                        pal: &palette,
                        mode,
                    };
                    ui::draw_analysis(frame.buffer_mut(), plant_area, &analysis);
                }
                if show_help {
                    shortcuts::draw(frame.buffer_mut(), area, &palette, mode);
                }
            }
            // Los cambios de color que no se notan no viajan a la terminal.
            // `DISKTUI_SIN_STEADY=1` lo apaga, para comparar.
            if std::env::var_os("DISKTUI_SIN_STEADY").is_none() {
                steady.apply(frame.buffer_mut(), area);
            }
            changed_avg += (steady.changed() - changed_avg) * 0.05;
        })?;

        // Ritmo de cuadros: el pedido, o menos en pausa y con ahorro de energía.
        paused_for = if session.playing() { 0.0 } else { paused_for + dt };
        let mut fps = args.energy.fps(args.fps, paused_for, idle.level() > 0.5, battery.on_battery());
        // Jugando hacen falta cuadros parejos: al menos 60 por segundo.
        if game.is_some() && session.playing() {
            fps = fps.max(60);
        }
        fps_now = fps;
        let frame_time = Duration::from_secs_f64(1.0 / fps as f64);
        next_frame += frame_time;
        let now = Instant::now();
        if next_frame > now {
            if game.is_some() {
                // Jugando, una tecla despierta al tiro: así el golpe se mide cuando se apretó.
                event::poll(next_frame - now)?;
            } else {
                std::thread::sleep(next_frame - now);
            }
        } else {
            next_frame = now;
        }
    }
}

/// Guarda la flor de la canción en el herbario si se escuchó al menos el 60%. Devuelve si
/// la guardó.
fn collect(track: &session::TrackInfo, listened: f32, song: &features::Song, garden: &Garden, pal: &Palette) -> bool {
    if !worth_collecting(track, listened) {
        return false;
    }
    let genes = garden.main().genes.unwrap_or_else(|| plant::Genes::from_song(song));
    herbarium::record(herbarium::Entry::new(&track.title, &track.artist, song, genes, pal));
    true
}

/// ¿La canción merece una flor? Debe ser real (no el demo ni un aviso), durar más de 20 s y
/// haberse escuchado al menos el 60%.
fn worth_collecting(track: &session::TrackInfo, listened: f32) -> bool {
    let Some(total) = track.duration.map(|d| d.as_secs_f32()).filter(|t| *t > 20.0) else { return false };
    track.known && listened >= 0.6 * total
}

/// Simula el demo hasta `secs` y devuelve un cuadro como texto con colores ANSI.
/// Al salir con una grabación a medias, lo grabado hasta ahí se guarda igual; y se espera a
/// que termine de escribirse todo lo que se está guardando (GIF, video, fondo de pantalla).
fn finish_gif(recording: Option<postcard::Recording>, job: impl Iterator<Item = std::sync::mpsc::Receiver<Result<std::path::PathBuf>>>) {
    for job in recording.map(postcard::Recording::finish).into_iter().chain(job) {
        let _ = job.recv();
    }
}

fn dump_frame(secs: f32, w: u16, h: u16, args: &Args) -> String {
    use ratatui::style::Color;
    let mut session = demo::DemoSession::new(75.0);
    let choice = args.scene.unwrap_or(SceneChoice::Fixed(SceneKind::Garden));
    let kind = choice.resolve(args.mood.unwrap_or(Mood::Happy));
    let speed = args.speed.unwrap_or(1.0);
    let mut stage = Stage::new(args.seed.unwrap_or(0xD3E0), Garden::new(0xD3E0, args.flowers.unwrap_or(3), args.petals));
    stage.force_mood(args.mood);
    // Depuración: una carátula de prueba para la escena portada y el tocadiscos.
    if let Some(cover) = std::env::var_os("DISKTUI_CARATULA").and_then(|p| std::fs::read(p).ok()).and_then(|b| palette::Cover::from_image_bytes(&b)) {
        stage.set_cover(Some(cover));
    }
    if args.clock {
        stage.set_clock(Some(args.hour.unwrap_or_else(paths::hour_now)));
    }
    let palette = Palette::default();
    let hud_rows = ui::rows(args.hud, h);
    let mut canvas = Canvas::new(w as usize, (h - hud_rows) as usize);
    let mut timeline = ui::Timeline::new();
    let dt = 1.0 / 60.0;
    let mut t = 0.0;
    let mut bands = analysis::Bands::default();
    while t < secs {
        let tick = session.tick(dt);
        bands = tick.bands;
        if let Some(mood) = args.mood {
            bands.song = demo::song_for(mood);
        }
        if let Some(p) = session.progress() {
            timeline.record(p, bands.intensity, bands.climax);
        }
        let frame = Frame {
            dt,
            bands: &bands,
            progress: session.progress().map(|p| (p * speed).min(1.0)),
            song_len: 75.0 / speed,
            playing: true,
        };
        stage.update(&frame, canvas.w, canvas.h);
        t += dt;
    }
    stage.draw(kind, &mut canvas, &palette);
    if let Some(f) = args.filter {
        f.apply(&mut canvas, 0.0);
    }
    // Depuración: DISKTUI_PNG=<ruta> guarda los píxeles del lienzo tal cual (un px por px de la escena), para
    // medirlos con herramientas de pixel art.
    if let Some(path) = std::env::var_os("DISKTUI_PNG") {
        let (pw, ph) = (canvas.w as u32, canvas.px_h() as u32);
        let img = image::RgbImage::from_fn(pw, ph, |x, y| {
            let (r, g, b) = canvas.pixels()[(y * pw + x) as usize].to_u8();
            image::Rgb([r, g, b])
        });
        let _ = img.save(path);
    }
    let area = Rect::new(0, 0, w, h);
    let mut buf = Buffer::empty(area);
    // Con `--reloj`, la hora en grande, como en el reproductor.
    let clock_below = if args.big_clock {
        use chrono::Timelike;
        let now = chrono::Local::now();
        bigclock::draw(&mut canvas, &bigclock::text(now.hour(), now.minute(), true), &palette)
    } else {
        None
    };
    canvas.render(&mut buf, Rect { height: h - hud_rows, ..area }, ColorMode::True);
    if let Some(row) = clock_below {
        ui::draw_centered_dim(&mut buf, Rect { height: h - hud_rows, ..area }, row, &summary::pretty_date(&paths::today()), ColorMode::True);
    }
    if hud_rows > 0 {
        let hud = ui::Hud {
            session: &session,
            pal: &palette,
            mode: ColorMode::True,
            timeline: &timeline,
            bands: &bands,
            scene: kind,
            auto_scene: choice == SceneChoice::Auto,
            favorite: false,
            sleep: None,
            notice: None,
        };
        ui::draw(&mut buf, Rect { y: h - hud_rows, height: hud_rows, ..area }, &hud);
    }

    let mut out = String::new();
    let sgr = |c: Color, base: u8| match c {
        Color::Rgb(r, g, b) => format!("\x1b[{};2;{r};{g};{b}m", base + 8),
        _ => format!("\x1b[{}m", base + 9),
    };
    for y in 0..h {
        for x in 0..w {
            let cell = &buf[(x, y)];
            out.push_str(&sgr(cell.fg, 30));
            out.push_str(&sgr(cell.bg, 40));
            out.push_str(cell.symbol());
        }
        out.push_str("\x1b[0m\n");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_real_songs_heard_mostly_through_are_collected() {
        let track = |secs: u64, known: bool| session::TrackInfo {
            title: "x".into(),
            artist: "y".into(),
            duration: Some(Duration::from_secs(secs)),
            known,
        };
        assert!(worth_collecting(&track(200, true), 125.0));
        assert!(!worth_collecting(&track(200, true), 100.0), "menos del 60%");
        assert!(!worth_collecting(&track(200, false), 200.0), "demo o aviso");
        assert!(!worth_collecting(&track(10, true), 10.0), "demasiado corta");
        let unknown_length = session::TrackInfo { duration: None, ..track(1, true) };
        assert!(!worth_collecting(&unknown_length, 500.0));
    }

    #[test]
    fn same_path_gives_the_same_seed() {
        assert_eq!(hash_str("a/b.mp3"), hash_str("a/b.mp3"));
        assert_ne!(hash_str("a/b.mp3"), hash_str("a/c.mp3"));
    }
}

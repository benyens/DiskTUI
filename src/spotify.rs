//! Modo Spotify: captura el audio que reproduce la app y lee título, artista, posición y
//! carátula. Sin Web API, sin OAuth, sin credenciales.
//!
//! En macOS, los datos salen de AppleScript y la carátula se descarga con `curl` (la única
//! llamada de red del programa). En Windows, todo sale de los controles multimedia del
//! sistema ([`crate::media_windows`]), carátula incluida, sin red.

// En Windows, lo de AppleScript queda compilado pero sin usar.
#![cfg_attr(windows, allow(dead_code))]

use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant};

use anyhow::{Result, anyhow};

use crate::analysis::{self, Bands};
use crate::capture::{self, Capture, CaptureOptions};
use crate::palette::{Cover, Palette};
use crate::session::{Session, Tick, TrackInfo, Warning, drain_bands};

/// App de música que se visualiza.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum App {
    Spotify,
    /// Apple Music (la app "Música" de macOS). Soporte experimental.
    Music,
}

impl App {
    /// Nombre con que AppleScript conoce a la app.
    pub fn script_name(self) -> &'static str {
        match self {
            App::Spotify => "Spotify",
            App::Music => "Music",
        }
    }

    pub fn display(self) -> &'static str {
        match self {
            App::Spotify => "Spotify",
            App::Music => "Apple Music",
        }
    }

    /// Parte del identificador de la app en los controles multimedia de Windows.
    #[cfg_attr(not(windows), allow(dead_code))]
    pub fn media_id(self) -> &'static str {
        match self {
            App::Spotify => "spotify",
            App::Music => "applemusic",
        }
    }

    /// Prefijo del bundle id de la app y sus procesos auxiliares, para el tap de audio.
    pub fn bundle_prefix(self) -> &'static str {
        match self {
            App::Spotify => "com.spotify.client",
            App::Music => "com.apple.Music",
        }
    }
}

/// Consulta para la app pedida. La de Apple Music sale de la de Spotify: mismo esqueleto,
/// otro identificador, duración en segundos y sin URL de carátula (se pide aparte).
fn query_script(app: App) -> String {
    match app {
        App::Spotify => QUERY.to_string(),
        App::Music => QUERY
            .replace("\"Spotify\"", "\"Music\"")
            .replace("(id of current track) as text", "(database ID of current track) as text")
            .replace("set dtDuration to duration of current track", "set dtDuration to (duration of current track) * 1000")
            .replace("        try\n            set dtArt to (artwork url of current track) as text\n        end try\n", ""),
    }
}

/// Apple Music no da una URL: la carátula se escribe a un archivo temporal.
fn music_artwork_script(path: &str) -> String {
    format!(
        "tell application \"Music\"\nset dtArtData to raw data of artwork 1 of current track\nend tell\n\
         set dtArtFile to open for access (POSIX file \"{path}\") with write permission\n\
         set eof of dtArtFile to 0\nwrite dtArtData to dtArtFile\nclose access dtArtFile\nreturn \"ok\""
    )
}

/// Separador de campos en la respuesta del AppleScript. Un texto raro a propósito: no
/// depende de saltos de línea y no aparece en títulos.
const SEP: &str = "|~|";

/// Devuelve `ok|~|estado|~|id|~|título|~|artista|~|duración ms|~|posición s|~|carátula|~|volumen`.
/// No abre Spotify si está cerrado. `player state` va sin `try`: si falta el permiso de
/// Automatización, el error debe salir. El resto va con `try` para que un campo ausente
/// (un podcast sin carátula, un archivo local) no bote toda la consulta.
///
/// Las variables llevan prefijo `dt` a propósito. AppleScript reserva palabras cortas que
/// parecen nombres inocentes: `st`, `nd`, `rd` y `th` son los sufijos de `1st`, `2nd`...
/// Usar `st` como variable da error de sintaxis (-2741).
const QUERY: &str = r#"
if application "Spotify" is running then
    tell application "Spotify"
        set dtSep to "|~|"
        set dtState to "stopped"
        set dtPlayer to player state
        if dtPlayer is playing then
            set dtState to "playing"
        else if dtPlayer is paused then
            set dtState to "paused"
        end if
        set dtId to ""
        set dtName to ""
        set dtArtist to ""
        set dtDuration to 0
        set dtPosition to 0
        set dtArt to ""
        set dtVolume to -1
        try
            set dtId to (id of current track) as text
        end try
        try
            set dtName to (name of current track) as text
        end try
        try
            set dtArtist to (artist of current track) as text
        end try
        try
            set dtDuration to duration of current track
        end try
        try
            set dtPosition to player position
        end try
        try
            set dtArt to (artwork url of current track) as text
        end try
        try
            set dtVolume to sound volume
        end try
        return "ok" & dtSep & dtState & dtSep & dtId & dtSep & dtName & dtSep & dtArtist & dtSep & (dtDuration as text) & dtSep & (dtPosition as text) & dtSep & dtArt & dtSep & (dtVolume as text)
    end tell
else
    return "closed"
end if
"#;

#[derive(Clone, Debug, Default, PartialEq)]
struct NowPlaying {
    id: String,
    title: String,
    artist: String,
    duration: Option<Duration>,
    position: f32,
    playing: bool,
    artwork_url: String,
    volume: Option<f32>,
}

/// Interpreta la salida del AppleScript. `None` = Spotify cerrado o sin canción cargada.
fn parse(output: &str) -> Option<NowPlaying> {
    let fields: Vec<&str> = output.trim_end_matches(['\r', '\n']).split(SEP).collect();
    if fields.len() < 9 || fields[0] != "ok" {
        return None;
    }
    // AppleScript escribe los decimales según la región: "12,5" en Chile. Y los números
    // grandes pueden venir en notación científica: "2,15E+5".
    let number = |s: &str| s.trim().replace(',', ".").parse::<f32>().ok();
    let id = fields[2].trim().to_string();
    let title = fields[3].trim().to_string();
    if id.is_empty() && title.is_empty() {
        return None;
    }
    Some(NowPlaying {
        playing: fields[1].trim() == "playing",
        // Sin id (archivo local), el título y el artista identifican la canción.
        id: if id.is_empty() { format!("{title}|{}", fields[4].trim()) } else { id },
        title,
        artist: fields[4].trim().to_string(),
        duration: number(fields[5]).filter(|ms| *ms > 0.0).map(|ms| Duration::from_secs_f32(ms / 1000.0)),
        position: number(fields[6]).unwrap_or(0.0).max(0.0),
        artwork_url: fields[7].trim().to_string(),
        volume: number(fields[8]).filter(|v| *v >= 0.0).map(|v| (v / 100.0).clamp(0.0, 1.0)),
    })
}

/// Windows: lo que suena, desde los controles multimedia del sistema.
#[cfg(windows)]
fn query(app: App) -> Result<Option<NowPlaying>, String> {
    Ok(crate::media_windows::query(app.media_id())?.map(|m| NowPlaying {
        // No hay id de pista: el título y el artista identifican la canción.
        id: format!("{}|{}", m.title, m.artist),
        title: m.title,
        artist: m.artist,
        duration: (m.duration > 0.0).then(|| Duration::from_secs_f32(m.duration)),
        position: m.position,
        playing: m.playing,
        artwork_url: String::new(),
        // Windows no expone el volumen de la app por aquí.
        volume: None,
    }))
}

/// Ejecuta la consulta. `Err` trae el mensaje de AppleScript (por ejemplo, permiso denegado).
#[cfg(not(windows))]
fn query(app: App) -> Result<Option<NowPlaying>, String> {
    let out = Command::new("osascript")
        .arg("-e")
        .arg(query_script(app))
        .output()
        .map_err(|e| format!("no se pudo ejecutar osascript: {e}"))?;
    if !out.status.success() {
        return Err(clean_error(&String::from_utf8_lossy(&out.stderr)));
    }
    Ok(parse(&String::from_utf8_lossy(&out.stdout)))
}

/// Quita el prefijo de posición ("123:145: execution error: ") del error de osascript.
fn clean_error(stderr: &str) -> String {
    let line = stderr.lines().next().unwrap_or("").trim();
    let msg = line.split_once("error: ").map(|(_, m)| m).unwrap_or(line);
    if msg.is_empty() { "AppleScript falló sin mensaje".into() } else { msg.to_string() }
}

/// Estado de Spotify en texto legible, más la respuesta cruda. Para el diagnóstico.
pub fn describe_state(app: App) -> Result<String, String> {
    let out = Command::new("osascript")
        .arg("-e")
        .arg(query_script(app))
        .output()
        .map_err(|e| format!("no se pudo ejecutar osascript: {e}"))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let raw = text.trim();
    Ok(match parse(&text) {
        Some(n) => format!(
            "{} · \"{}\" — {} · {:.0} s de {:.0} s · carátula: {}\n    crudo: {raw}",
            if n.playing { "reproduciendo" } else { "en pausa" },
            n.title,
            n.artist,
            n.position,
            n.duration.map(|d| d.as_secs_f32()).unwrap_or(0.0),
            if n.artwork_url.is_empty() { "sin URL" } else { "con URL" },
        ),
        None => format!("sin canción · crudo: {raw}"),
    })
}

/// Descarga la carátula de la canción actual y dice si se pudo leer. Para el diagnóstico.
pub fn describe_artwork(app: App) -> String {
    let Ok(Some(now)) = query(app) else { return "no hay canción".into() };
    match artwork(app, &now.artwork_url) {
        None => format!("no se pudo descargar {}", now.artwork_url),
        Some(bytes) => match Palette::from_image_bytes(&bytes) {
            Some(p) => {
                let (r, g, b) = p.petal.to_u8();
                format!("ok: {} bytes · color de pétalos #{r:02x}{g:02x}{b:02x}", bytes.len())
            }
            None => format!("descargada ({} bytes) pero no es JPEG ni PNG legible", bytes.len()),
        },
    }
}

fn osascript(script: &str) -> Option<String> {
    let out = Command::new("osascript").arg("-e").arg(script).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Bytes de la carátula de la canción actual.
#[cfg(windows)]
fn artwork(app: App, _url: &str) -> Option<Vec<u8>> {
    crate::media_windows::thumbnail(app.media_id())
}

/// Bytes de la carátula de la canción actual.
#[cfg(not(windows))]
fn artwork(app: App, url: &str) -> Option<Vec<u8>> {
    match app {
        App::Spotify => fetch_artwork(url),
        App::Music => {
            let path = format!("/tmp/disktui-art-{}", std::process::id());
            osascript(&music_artwork_script(&path))?;
            let bytes = std::fs::read(&path).ok();
            let _ = std::fs::remove_file(&path);
            bytes.filter(|b| !b.is_empty())
        }
    }
}

/// Descarga la carátula. Solo acepta URLs https.
fn fetch_artwork(url: &str) -> Option<Vec<u8>> {
    if !url.starts_with("https://") {
        return None;
    }
    let out = Command::new("curl")
        .args(["-sL", "--max-time", "6", "--proto", "=https", "--"])
        .arg(url)
        .output()
        .ok()?;
    (out.status.success() && !out.stdout.is_empty()).then_some(out.stdout)
}

enum Command_ {
    PlayPause,
    Volume(i32),
    /// +1 siguiente, −1 anterior.
    Skip(i32),
    /// Segundos a adelantar (negativo: retroceder).
    Seek(f32),
    Shuffle,
    Repeat,
    /// Volumen exacto (0 a 1), para el temporizador para dormir.
    SetVolume(f32),
}

enum Update {
    State(Result<Option<NowPlaying>, String>),
    Palette(Palette, Option<Cover>),
    /// Resultado de una orden, para mostrarlo.
    Notice(String),
}

/// AppleScript que alterna el aleatorio o el repetir y devuelve cómo quedó.
#[cfg_attr(windows, allow(dead_code))]
fn toggle_script(app: App, shuffle: bool) -> String {
    let name = app.script_name();
    let body = match (app, shuffle) {
        (App::Spotify, true) => "set shuffling to not shuffling\nreturn shuffling as text",
        (App::Spotify, false) => "set repeating to not repeating\nreturn repeating as text",
        (App::Music, true) => "set shuffle enabled to not shuffle enabled\nreturn shuffle enabled as text",
        (App::Music, false) => {
            "if song repeat is off then\nset song repeat to all\nelse if song repeat is all then\nset song repeat to one\nelse\nset song repeat to off\nend if\nreturn song repeat as text"
        }
    };
    format!("tell application \"{name}\"\n{body}\nend tell")
}

/// Convierte la respuesta de `toggle_script` en el aviso.
#[cfg_attr(windows, allow(dead_code))]
fn toggle_notice(shuffle: bool, answer: Option<&str>) -> String {
    let what = if shuffle { "aleatorio" } else { "repetir" };
    match answer.map(str::trim) {
        Some("true") => format!("{what}: encendido"),
        Some("false") | Some("off") => format!("{what}: apagado"),
        Some("all") => "repetir: la lista".into(),
        Some("one") => "repetir: esta canción".into(),
        _ => format!("no se pudo cambiar el {what}"),
    }
}

/// Ejecuta una orden del teclado en la app. Devuelve un aviso si la orden lo tiene.
#[cfg(not(windows))]
fn run_command(app: App, command: Command_) -> Option<String> {
    let name = app.script_name();
    match command {
        Command_::SetVolume(v) => {
            osascript(&format!("tell application \"{name}\" to set sound volume to {}", (v.clamp(0.0, 1.0) * 100.0).round() as u32));
        }
        Command_::Shuffle | Command_::Repeat => {
            let shuffle = matches!(command, Command_::Shuffle);
            let answer = osascript(&toggle_script(app, shuffle));
            return Some(toggle_notice(shuffle, answer.as_deref()));
        }
        Command_::PlayPause => {
            osascript(&format!("tell application \"{name}\" to playpause"));
        }
        Command_::Volume(steps) => {
            osascript(&format!(
                "tell application \"{name}\"\nset dtVolume to (sound volume) + ({})\nif dtVolume > 100 then set dtVolume to 100\nif dtVolume < 0 then set dtVolume to 0\nset sound volume to dtVolume\nend tell",
                steps * 5
            ));
        }
        Command_::Seek(seconds) => {
            osascript(&format!(
                "tell application \"{name}\"\nset dtTarget to (player position) + ({seconds})\nif dtTarget < 0 then set dtTarget to 0\nset player position to dtTarget\nend tell"
            ));
        }
        Command_::Skip(direction) => {
            let verb = if direction > 0 { "next track" } else { "previous track" };
            osascript(&format!("tell application \"{name}\" to {verb}"));
        }
    }
    None
}

/// Ejecuta una orden del teclado en la app. El volumen no: Windows no lo expone por los
/// controles multimedia, se usa el del sistema.
#[cfg(windows)]
fn run_command(app: App, command: Command_) -> Option<String> {
    use crate::media_windows::{Control, Toggle, control, toggle};
    let id = app.media_id();
    match command {
        Command_::PlayPause => control(id, Control::PlayPause),
        Command_::Skip(direction) => control(id, if direction > 0 { Control::Next } else { Control::Previous }),
        Command_::Seek(seconds) => control(id, Control::Seek(seconds)),
        Command_::Volume(_) | Command_::SetVolume(_) => {}
        Command_::Shuffle => return Some(toggle(id, Toggle::Shuffle)),
        Command_::Repeat => return Some(toggle(id, Toggle::Repeat)),
    }
    None
}

/// Intentos para conseguir la carátula de una canción nueva: en Windows la app a veces la
/// publica un poco después que el título.
const ARTWORK_TRIES: u32 = 4;

/// Hilo que consulta a Spotify una vez por segundo y atiende los comandos del teclado.
fn spawn_poller(app: App, tx: Sender<Update>, commands: Receiver<Command_>, stop: Arc<AtomicBool>) {
    let _ = thread::Builder::new().name("disktui-spotify".into()).spawn(move || {
        let mut current_id = String::new();
        // Canción cuya carátula falta, y cuántas veces se ha intentado.
        let mut pending: Option<(NowPlaying, u32)> = None;
        while !stop.load(Ordering::Relaxed) {
            let now = query(app);
            let wait = poll_interval(&now);
            let new_track = now.as_ref().ok().and_then(|n| n.as_ref()).filter(|n| n.id != current_id).cloned();
            if tx.send(Update::State(now)).is_err() {
                break;
            }
            if let Some(track) = new_track {
                current_id = track.id.clone();
                pending = Some((track, 0));
            }
            if let Some((track, tries)) = pending.take() {
                let bytes = artwork(app, &track.artwork_url);
                if bytes.is_none() && tries + 1 < ARTWORK_TRIES {
                    pending = Some((track, tries + 1));
                } else {
                    let palette = bytes.as_deref().and_then(Palette::from_image_bytes).unwrap_or_default();
                    let cover = bytes.as_deref().and_then(Cover::from_image_bytes);
                    if tx.send(Update::Palette(palette, cover)).is_err() {
                        break;
                    }
                }
            }
            // Espera 1 s, o menos si llega un comando: tras ejecutarlo se vuelve a consultar.
            match commands.recv_timeout(wait) {
                Ok(command) => {
                    if let Some(text) = run_command(app, command)
                        && tx.send(Update::Notice(text)).is_err()
                    {
                        break;
                    }
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break,
            }
        }
    });
}

/// Anticipa el cambio de canción: Spotify avisa la canción nueva hasta un segundo tarde
/// (se consulta cada segundo), así que el cambio se anuncia apenas la actual llega al final.
/// Cuando después llega la nueva, ya no se anuncia otra vez.
#[derive(Default, Debug)]
struct EndWatch {
    fired: bool,
}

impl EndWatch {
    /// Segundos antes del final en que se anuncia.
    const LEAD: f32 = 0.35;

    /// Se llama cada cuadro. `true` si hay que anunciar el cambio ahora.
    fn near_end(&mut self, playing: bool, position: f32, duration: Option<f32>) -> bool {
        let Some(total) = duration.filter(|d| *d > 10.0) else { return false };
        if position < total - 2.0 {
            // Volvió atrás (repetir la canción, adelantar con las flechas): se rearma.
            self.fired = false;
            return false;
        }
        if !self.fired && playing && position >= total - Self::LEAD {
            self.fired = true;
            return true;
        }
        false
    }

    /// Llegó otra canción. `true` si el cambio ya se había anunciado.
    fn arrived(&mut self) -> bool {
        std::mem::take(&mut self.fired)
    }
}

/// Espera entre consultas: cerca del final, más seguido, para notar la canción nueva al tiro.
fn poll_interval(now: &Result<Option<NowPlaying>, String>) -> Duration {
    let near_end = match now {
        Ok(Some(n)) if n.playing => n.duration.is_some_and(|d| d.as_secs_f32() - n.position < 4.0),
        _ => false,
    };
    Duration::from_millis(if near_end { 250 } else { 1000 })
}

pub struct SpotifySession {
    app: App,
    capture: Capture,
    rx: Receiver<Bands>,
    last: Bands,
    stop: Arc<AtomicBool>,
    updates: Receiver<Update>,
    commands: Sender<Command_>,
    now: Option<NowPlaying>,
    /// Momento en que llegó `now`, para interpolar la posición entre consultas.
    now_at: Instant,
    info: TrackInfo,
    current_id: String,
    /// Segundos seguidos reproduciendo sin que llegue señal.
    silent_for: f32,
    started: Instant,
    /// Último error de AppleScript (casi siempre, falta el permiso de Automatización).
    script_error: Option<String>,
    end: EndWatch,
}

impl SpotifySession {
    pub fn open(app: App, device: Option<String>, global: bool) -> Result<Self> {
        let options = CaptureOptions { device, global, bundle_prefix: app.bundle_prefix() };
        let mut capture = capture::open(&options)?;
        let consumer = capture.consumer.take().ok_or_else(|| anyhow!("captura sin buffer"))?;

        let stop = Arc::new(AtomicBool::new(false));
        let (tx, rx) = mpsc::channel();
        analysis::spawn(consumer, capture.link.clone(), tx, stop.clone());

        let (update_tx, updates) = mpsc::channel();
        let (commands, command_rx) = mpsc::channel();
        spawn_poller(app, update_tx, command_rx, stop.clone());

        Ok(SpotifySession {
            app,
            capture,
            rx,
            last: Bands::default(),
            stop,
            updates,
            commands,
            now: None,
            now_at: Instant::now(),
            info: TrackInfo { title: format!("Esperando a {}…", app.display()), ..TrackInfo::default() },
            current_id: String::new(),
            silent_for: 0.0,
            started: Instant::now(),
            script_error: None,
            end: EndWatch::default(),
        })
    }
}

impl Session for SpotifySession {
    fn clip(&self) -> Option<std::sync::Arc<crate::clip::ClipRing>> {
        Some(self.capture.link.clip.clone())
    }

    fn tick(&mut self, dt: f32) -> Tick {
        let mut tick = Tick { bands: drain_bands(&self.rx, &mut self.last), ..Tick::default() };
        while let Ok(update) = self.updates.try_recv() {
            match update {
                Update::Palette(p, cover) => {
                    tick.palette = Some(p);
                    tick.cover = cover;
                }
                Update::Notice(text) => tick.notice = Some(text),
                Update::State(state) => {
                    self.now_at = Instant::now();
                    match &state {
                        Ok(Some(n)) => {
                            if n.id != self.current_id {
                                // Si ya se anunció al llegar al final, no se repite.
                                let announced = self.end.arrived();
                                // La primera canción no marchita nada: aún no hay planta.
                                tick.new_track = !self.current_id.is_empty() && !announced;
                                self.current_id = n.id.clone();
                                // El análisis olvida el tempo y la tonalidad de la anterior.
                                if !announced {
                                    self.capture.link.reset.store(true, Ordering::Relaxed);
                                }
                            }
                            self.info = TrackInfo {
                                title: n.title.clone(),
                                artist: n.artist.clone(),
                                duration: n.duration,
                                known: true,
                            };
                            self.script_error = None;
                        }
                        Ok(None) => {
                            self.info = TrackInfo {
                                title: format!("{} sin canción", self.app.display()),
                                ..TrackInfo::default()
                            };
                            self.script_error = None;
                        }
                        // El error completo va al panel de detalles; el título queda corto.
                        Err(e) => {
                            self.info = TrackInfo {
                                title: format!("Sin datos de {}", self.app.display()),
                                ..TrackInfo::default()
                            };
                            self.script_error = Some(e.clone());
                        }
                    }
                    self.now = state.ok().flatten();
                }
            }
        }
        // La canción llegó al final: el cambio se anuncia ya, sin esperar la consulta.
        let total = self.info.duration.map(|d| d.as_secs_f32());
        if self.end.near_end(self.playing(), self.position().as_secs_f32(), total) && !self.current_id.is_empty() {
            tick.new_track = true;
            self.capture.link.reset.store(true, Ordering::Relaxed);
        }
        if self.playing() && tick.bands.level < 0.01 {
            self.silent_for += dt;
        } else {
            self.silent_for = 0.0;
        }
        tick
    }

    fn track(&self) -> &TrackInfo {
        &self.info
    }

    fn position(&self) -> Duration {
        let Some(n) = &self.now else { return Duration::ZERO };
        let mut pos = n.position;
        if n.playing {
            pos += self.now_at.elapsed().as_secs_f32();
        }
        if let Some(total) = n.duration {
            pos = pos.min(total.as_secs_f32());
        }
        Duration::from_secs_f32(pos)
    }

    fn playing(&self) -> bool {
        match &self.now {
            Some(n) => n.playing,
            // Sin datos de Spotify, manda el audio: si llega señal, la escena sigue creciendo.
            None => self.last.level > 0.02,
        }
    }

    fn toggle_pause(&mut self) {
        let _ = self.commands.send(Command_::PlayPause);
    }

    fn change_volume(&mut self, steps: i32) {
        let _ = self.commands.send(Command_::Volume(steps));
    }

    fn skip(&mut self, direction: i32) {
        let _ = self.commands.send(Command_::Skip(direction));
    }

    fn seek(&mut self, seconds: f32) {
        let _ = self.commands.send(Command_::Seek(seconds));
        // La barra salta de inmediato; la próxima consulta trae la posición real.
        if let Some(n) = &mut self.now {
            n.position = (n.position + seconds).max(0.0);
        }
    }

    fn volume(&self) -> Option<f32> {
        self.now.as_ref().and_then(|n| n.volume)
    }

    fn toggle_shuffle(&mut self) -> bool {
        self.commands.send(Command_::Shuffle).is_ok()
    }

    /// En Windows el volumen de la app no se puede fijar: el temporizador solo pausa.
    fn set_volume(&mut self, volume: f32) -> bool {
        if cfg!(windows) {
            return false;
        }
        if let Some(n) = &mut self.now {
            n.volume = Some(volume);
        }
        self.commands.send(Command_::SetVolume(volume)).is_ok()
    }

    fn toggle_repeat(&mut self) -> bool {
        self.commands.send(Command_::Repeat).is_ok()
    }

    fn label(&self) -> String {
        format!("{} · {}", self.app.display(), self.capture.label)
    }

    fn warning(&self) -> Option<Warning> {
        let app = self.app.display();
        // Con Spotify en volumen 0 el silencio es esperable: el tap captura después del
        // control de volumen de la app. No es un problema de permisos.
        let muted = self.volume().is_some_and(|v| v < 0.03);
        if self.silent_for > 4.0 && muted {
            Some(Warning::new("volumen 0", format!("{app} está en volumen 0. Sube el volumen con +.")))
        } else if self.silent_for > 4.0 {
            let advice = if cfg!(windows) {
                "DiskTUI escucha la salida de audio predeterminada de Windows: revisa que la app \
                 suene por ahí (Configuración → Sistema → Sonido)."
            } else {
                "Revisa el permiso de grabación de audio del sistema para la terminal (README, \
                 sección Modo Spotify) o prueba `disktui --diagnostico`."
            };
            Some(Warning::new("sin señal", format!("{app} está sonando pero no llega audio. {advice}")))
        } else if let Some(e) = &self.script_error {
            Some(Warning::new(
                "sin datos",
                format!("No se pudo leer la canción de {app}. AppleScript respondió: {e}"),
            ))
        } else if let Some(note) = &self.capture.note {
            // El aviso de arranque se ve en el reproductor solo si es un problema.
            let early = self.started.elapsed() < Duration::from_secs(8);
            Some(if early && note.starts_with("No hubo señal") { Warning::new("sin señal", note.clone()) } else { Warning::quiet(note.clone()) })
        } else {
            None
        }
    }
}

impl Drop for SpotifySession {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_applescript_output_with_comma_decimals() {
        let out = "ok|~|playing|~|spotify:track:abc|~|Canción|~|Artista|~|215000|~|12,5|~|https://i.scdn.co/image/x|~|80\n";
        let n = parse(out).unwrap();
        assert!(n.playing);
        assert_eq!(n.title, "Canción");
        assert_eq!(n.duration, Some(Duration::from_secs(215)));
        assert!((n.position - 12.5).abs() < 1e-4);
        assert_eq!(n.volume, Some(0.8));
    }

    #[test]
    fn parses_scientific_notation_and_missing_fields() {
        // Duración en notación científica, sin carátula ni volumen (los `try` fallaron).
        let n = parse("ok|~|paused|~||~|Tema local|~|Alguien|~|2,15E+5|~|0|~||~|-1").unwrap();
        assert!(!n.playing);
        assert_eq!(n.duration, Some(Duration::from_secs(215)));
        assert_eq!(n.volume, None);
        assert_eq!(n.id, "Tema local|Alguien");
    }

    #[test]
    fn closed_or_empty_is_none() {
        assert!(parse("closed\n").is_none());
        assert!(parse("ok|~|stopped|~||~||~||~|0|~|0|~||~|50").is_none());
    }

    #[test]
    fn script_variables_are_not_reserved_words() {
        // Toda variable asignada con `set X to` debe llevar el prefijo `dt`, salvo la
        // propiedad `sound volume` de Spotify.
        let scripts = [query_script(App::Spotify), query_script(App::Music), music_artwork_script("/tmp/x")];
        for script in &scripts {
            for line in script.lines().map(str::trim).filter(|l| l.starts_with("set ")) {
                let name = line.trim_start_matches("set ").split(" to ").next().unwrap();
                let allowed = name.starts_with("dt") || name == "sound volume" || name == "eof of dtArtFile";
                assert!(allowed, "variable sin prefijo: {name}");
            }
            // Y los sufijos ordinales no aparecen sueltos en ninguna parte.
            for word in script.split(|c: char| !c.is_alphanumeric()) {
                assert!(!["st", "nd", "rd", "th"].contains(&word), "palabra reservada: {word}");
            }
        }
    }

    #[test]
    fn apple_music_script_differs_where_it_must() {
        let music = query_script(App::Music);
        assert!(music.contains("tell application \"Music\"") && !music.contains("Spotify"));
        assert!(music.contains("database ID of current track"));
        assert!(music.contains("(duration of current track) * 1000"));
        // Music no tiene `artwork url`: dejarlo sería un error de sintaxis.
        assert!(!music.contains("artwork url"));
        // El de Spotify queda intacto.
        assert!(query_script(App::Spotify).contains("artwork url of current track"));
    }

    #[test]
    fn cleans_osascript_errors() {
        let raw = "34:46: execution error: No autorizado para enviar eventos Apple a Spotify. (-1743)\n";
        assert_eq!(clean_error(raw), "No autorizado para enviar eventos Apple a Spotify. (-1743)");
    }

    #[test]
    fn the_change_is_announced_once_at_the_end() {
        let mut w = EndWatch::default();
        let total = Some(200.0);
        assert!(!w.near_end(true, 100.0, total));
        assert!(!w.near_end(true, 199.5, total));
        assert!(w.near_end(true, 199.7, total));
        // Solo una vez, aunque siga en el final.
        assert!(!w.near_end(true, 199.9, total));
        // Llega la canción nueva: ya estaba anunciada.
        assert!(w.arrived());
        assert!(!w.near_end(true, 0.5, Some(180.0)));
        // Una canción que cambia sin pasar por el final (saltada) no estaba anunciada.
        assert!(!w.arrived());
        // En pausa o sin duración, nada.
        assert!(!w.near_end(false, 179.9, Some(180.0)));
        assert!(!w.near_end(true, 5.0, None));
        // Repetir la misma canción: al volver al inicio se rearma.
        assert!(w.near_end(true, 179.8, Some(180.0)));
        assert!(!w.near_end(true, 1.0, Some(180.0)));
        assert!(w.near_end(true, 179.8, Some(180.0)));
    }

    #[test]
    fn polls_faster_near_the_end() {
        let song = |position: f32, playing: bool| NowPlaying {
            id: "x".into(),
            title: "t".into(),
            artist: "a".into(),
            duration: Some(Duration::from_secs(200)),
            position,
            playing,
            artwork_url: String::new(),
            volume: None,
        };
        assert_eq!(poll_interval(&Ok(Some(song(100.0, true)))), Duration::from_secs(1));
        assert_eq!(poll_interval(&Ok(Some(song(198.0, true)))), Duration::from_millis(250));
        assert_eq!(poll_interval(&Ok(Some(song(198.0, false)))), Duration::from_secs(1));
        assert_eq!(poll_interval(&Ok(None)), Duration::from_secs(1));
    }

    #[test]
    fn shuffle_and_repeat_scripts_and_answers() {
        let s = toggle_script(App::Spotify, true);
        assert!(s.contains("tell application \"Spotify\"") && s.contains("set shuffling to not shuffling"));
        assert!(toggle_script(App::Spotify, false).contains("set repeating to not repeating"));
        assert!(toggle_script(App::Music, true).contains("shuffle enabled"));
        assert!(toggle_script(App::Music, false).contains("song repeat"));
        assert_eq!(toggle_notice(true, Some("true\n")), "aleatorio: encendido");
        assert_eq!(toggle_notice(false, Some("false")), "repetir: apagado");
        assert_eq!(toggle_notice(false, Some("one")), "repetir: esta canción");
        assert_eq!(toggle_notice(true, None), "no se pudo cambiar el aleatorio");
    }

    #[test]
    fn artwork_must_be_https() {
        assert!(fetch_artwork("file:///etc/passwd").is_none());
        assert!(fetch_artwork("http://example.com/a.jpg").is_none());
    }
}

<div align="center">

# 🌸 DiskTUI

**Tu música, convertida en paisaje dentro de la terminal.**

Un visualizador de audio para macOS y Windows, escrito en Rust. Escucha la canción, entiende su
ánimo y la convierte en una escena viva: un jardín que florece, fuegos artificiales sobre
un lago, un tren de noche, medusas en el fondo del mar. Todo con los colores de la
carátula.

![Rust](https://img.shields.io/badge/Rust-1.89%2B-orange?logo=rust)
![macOS](https://img.shields.io/badge/macOS-Apple%20Silicon%20%7C%20Intel-lightgrey?logo=apple)
![Windows](https://img.shields.io/badge/Windows-experimental-0078D6?logo=windows)
[![Pruebas](https://github.com/benyens/DiskTUI/actions/workflows/ci.yml/badge.svg)](https://github.com/benyens/DiskTUI/actions/workflows/ci.yml)
![TUI](https://img.shields.io/badge/TUI-ratatui-blue)
![audio local](https://img.shields.io/badge/audio-100%25%20local-green)
![Vibecoded](https://img.shields.io/badge/vibecoded-con%20Claude-8A2BE2)

<img src="docs/escenas.gif" alt="Las veintiocho escenas de DiskTUI, una tras otra" width="90%">

<sub>Las veintiocho escenas, generadas desde la salida real del programa (`--demo`).</sub>

**[Instalar](#instalación) · [Usar](#uso) · [Escenas](#escenas) · [Cómo entiende la canción](#cómo-entiende-la-canción) · [Vibecoded](#hecho-con-vibe-coding)**

</div>

---

## Qué hace

- 🎭 **Entiende el ánimo de la canción** (alegre, serena, nostálgica, triste, intensa) y
  elige escena y clima: sol, atardecer, noche, lluvia o tormenta. El clima cambia dentro de
  la canción: el verso calma, el coro agita.
- 🥁 **Sigue el pulso**: estima el tempo y predice cada golpe; la escena se mece al compás.
- 💥 **Siente los clímax**: sabe cuándo entra el coro o cae el drop, y la escena estalla.
- 🌼 **Una flor única por canción**, guardada en tu **herbario**, con póster para compartir.
  Marca tus favoritas con `f` y filtra el herbario por ellas.
- 🖱️ **Click en la escena** y responde: un fuego artificial, una mariposa, un pez, un cometa…
- 🎬 **Tarjeta con el título** al empezar cada canción (se apaga con `t`).
- 🦋 **Transiciones entre canciones**: mariposas, pétalos, iris, ola o destellos.
- 📋 **Tu lista de escenas**: elige entre cuáles se turna la automática, y si van según
  el ánimo, al azar o en orden.
- 🎨 **Colores de la carátula** en todo: pétalos, velas, fuegos, medusas.
- 🎧 **Spotify, Apple Music o archivos** (mp3, flac, wav, ogg, m4a).
- 📸 **Para compartir**: postal PNG, GIF, historia vertical en video MP4 con el sonido que
  estaba sonando (con ffmpeg) y fondo de pantalla 4K (`w`). Con las letras encendidas, la
  línea que suena va de subtítulo.
- 🎁 **Wrapped**: tu semana, tu mes o todo en un video vertical con tarjetas animadas.
- 🎤 **Letras sincronizadas** (opcional) que se iluminan mientras se cantan, y un **modo
  karaoke** (`k`) con la línea en grande.
- 🎬 **Cartelera de escenas** (`/`): todas en vivo, como al elegir una película, con
  búsqueda.
- 🎞️ **Filtros de imagen** (`i`): CRT, película antigua, sueño, noir, retro de 16 colores,
  y dos de texto: **ASCII** y **Matrix**.
- 🎮 **Minijuego de ritmo** (`j`): flechas que caen al compás de lo que suena, con
  calibración de la sincronía (`c`).
- ⌨️ **Atajos a la vista** (`?`): todas las teclas en un panel sobre la escena.
- ⏰ **Reloj grande** (`o`): deja DiskTUI de fondo como reloj de escritorio; aparece solo
  cuando la música lleva un rato en pausa.
- 🔒 **Local y sin cuentas.** El audio se analiza en tu equipo. Las únicas consultas a
  internet son la carátula en modo Spotify y, si las enciendes, las letras.

## Escenas

| | |
| :---: | :---: |
| <img src="docs/jardin.png" alt="Jardín"> | <img src="docs/fuegos.png" alt="Fuegos artificiales"> |
| 🌱 **Jardín** · un brote sale de la tierra y florece | 🎆 **Fuegos artificiales** · un festival de verano junto al lago |
| <img src="docs/oceano.png" alt="Océano"> | <img src="docs/tren.png" alt="Tren nocturno"> |
| ⛵ **Océano** · un velero cruza el mar hasta el faro | 🚆 **Tren nocturno** · un poste cruza la ventana en cada pulso |
| <img src="docs/fondo.png" alt="Fondo del mar"> | <img src="docs/fogata.png" alt="Fogata"> |
| 🪼 **Fondo del mar** · medusas que laten con el bombo | 🔥 **Fogata** · arde al ritmo y queda en brasas al final |
| <img src="docs/sistema.png" alt="Sistema solar"> | <img src="docs/ciudad.png" alt="Ciudad"> |
| 🪐 **Sistema solar** · estrellas, un sol y planetas al azar | 🌆 **Ciudad** · edificios que suben y ventanas que siguen la música |
| <img src="docs/cerezos.png" alt="Cerezos"> | <img src="docs/lofi.png" alt="Cuarto lofi"> |
| 🌸 **Cerezos** · un sakura florece y suelta pétalos con cada golpe | 🐈 **Cuarto lofi** · lluvia en la ventana, un gato al compás y un tocadiscos con la carátula de lo que suena |
| <img src="docs/aurora.png" alt="Aurora boreal"> | <img src="docs/mariposas.png" alt="Mariposas"> |
| 🌌 **Aurora boreal** · cortinas de luz sobre un lago helado | 🦋 **Mariposas** · una migración que cruza la pradera en diagonal hacia arriba |
| <img src="docs/ruta.png" alt="Ruta costera"> | <img src="docs/bosque.png" alt="Bosque"> |
| 🚗 **Ruta costera** · un auto maneja junto al mar; el tempo pone la velocidad | 🌳 **Bosque** · brota, crece y florece durante la canción |
| <img src="docs/concierto.png" alt="Concierto"> | <img src="docs/callejon.png" alt="Callejón"> |
| 🎤 **Concierto** · pantalla LED, luces que barren al ritmo y un público que salta | 🏮 **Callejón** · neón, faroles y lluvia en un callejón japonés que se refleja en el suelo mojado |
| <img src="docs/estanque.png" alt="Estanque"> | <img src="docs/tormenta.png" alt="Tormenta en alta mar"> |
| 🐟 **Estanque** · kois que nadan entre nenúfares y flores de loto | ⛈️ **Tormenta** · un barco entre olas que crecen con los graves; relámpagos en los clímax |
| <img src="docs/nieve.png" alt="Pueblo nevado"> | <img src="docs/globos.png" alt="Globos aerostáticos"> |
| 🏘️ **Pueblo nevado** · las ventanas se encienden durante la canción; en el clímax suena la campana | 🎈 **Globos** · globos aerostáticos sobre un valle; encienden el quemador al pulso |
| <img src="docs/portada.png" alt="Portada"> | <img src="docs/synthwave.png" alt="Synthwave"> |
| 💿 **Portada** · la carátula de lo que suena en pixel art, que se enfoca con el coro | 🌇 **Synthwave** · sol retro y una cuadrícula de neón que corre al ritmo |
| <img src="docs/linternas.png" alt="Linternas"> | <img src="docs/ventana.png" alt="Ventana con lluvia"> |
| 🏮 **Linternas** · linternas de papel que suben desde un lago y llenan el cielo | 🌧️ **Ventana con lluvia** · la ciudad desenfocada tras un vidrio empañado; las gotas resbalan con el pulso |
| <img src="docs/hiperespacio.png" alt="Hiperespacio"> | <img src="docs/feria.png" alt="Feria"> |
| 🚀 **Hiperespacio** · estrellas en rayas a la velocidad de la canción, y un salto en el clímax | 🎡 **Feria** · una rueda de la fortuna con juegos de luces al compás y un carrusel |
| <img src="docs/desierto.png" alt="Desierto"> | <img src="docs/espectro.png" alt="Espectro"> |
| 🐪 **Desierto** · la vía láctea sobre las dunas y una caravana que camina al compás | 📊 **Espectro** · el analizador de siempre: barras con tapitas, osciloscopio y modo radial |

Con la escena en *automática* (el valor por defecto), cada canción elige la suya según su
ánimo. La tecla `e` las recorre a mano.

<div align="center">
<img src="docs/climas.png" alt="El mismo jardín bajo cuatro ánimos: alegre, serena, triste e intensa" width="90%">
<br>
<sub>El mismo jardín con cuatro ánimos: alegre, serena, triste e intensa.</sub>
</div>

## Instalación

Necesitas macOS, [Rust](https://rustup.rs) 1.89 o superior y una terminal con color de
24 bits (Ghostty, iTerm2, Kitty, WezTerm). Sin eso último cae solo a 256 colores.

**Sin instalar Rust:** cada versión publicada trae ejecutables para Mac (Apple Silicon e
Intel), Windows y Linux en [Releases](https://github.com/benyens/DiskTUI/releases).
Descomprime y ejecuta `disktui`. En Mac, la primera vez que lo abras desde una descarga,
quítale la marca de cuarentena: `xattr -d com.apple.quarantine disktui`.

**Opcional, para los videos:** [ffmpeg](https://ffmpeg.org) (`brew install ffmpeg` en Mac,
`winget install Gyan.FFmpeg` en Windows). Con él, la historia (`v`) y el wrapped salen en
MP4 de 1080×1920; sin él, en GIF.

Con Homebrew:

```sh
brew tap benyens/disktui https://github.com/benyens/DiskTUI
brew install --HEAD disktui
```

O desde el código:

```sh
git clone https://github.com/benyens/DiskTUI && cd DiskTUI
cargo install --path .
```

La primera compilación tarda un par de minutos. Queda el comando `disktui`:

```sh
disktui
```

Si la terminal no lo encuentra, agrega `~/.cargo/bin` a tu PATH:
`echo 'export PATH="$HOME/.cargo/bin:$PATH"' >> ~/.zshrc` y abre otra terminal.

Para probar sin instalar: `cargo run --release`.

### En Windows (experimental)

Funcionan el demo, el modo archivo y el **modo Spotify**. En Windows, DiskTUI escucha todo
el audio del sistema (no solo el de Spotify) y lee título, artista, carátula y posición de
los controles multimedia de Windows, los mismos del panel de volumen. Play/pausa, `n`/`p` y
las flechas funcionan; el volumen se maneja con el de Windows.

1. Instala las herramientas de compilación de C++ y Rust, en PowerShell:

   ```powershell
   winget install Microsoft.VisualStudio.2022.BuildTools --override "--add Microsoft.VisualStudio.Workload.VCTools --includeRecommended --passive --wait"
   winget install Rustlang.Rustup
   ```

   Cierra y abre la terminal para que encuentre `cargo`.

2. Instala DiskTUI:

   ```powershell
   cargo install --git https://github.com/benyens/DiskTUI
   ```

3. Ábrelo en **Windows Terminal** (tiene color de 24 bits):

   ```powershell
   disktui                  # menú, con Spotify por defecto
   disktui --spotify
   disktui --demo
   disktui "C:\ruta\a\cancion.mp3"
   ```

En Windows, la configuración, el herbario y las correcciones quedan en
`%APPDATA%\DiskTUI`, y las imágenes en `Imágenes\DiskTUI`. Si se ve entrecortado, prueba
`--fps 30`.

## Uso

`disktui` a secas abre el **menú de inicio**, sobre una vista previa animada:

<div align="center"><img src="docs/menu.png" alt="Menú de inicio" width="70%"></div>

- Viene apuntando a **Spotify**: Enter y empieza.
- `↑` `↓` eligen fila, `←` `→` cambian el valor, `Esc` sale.
- Con fuente *Archivo*, escribe la ruta o arrastra el archivo a la terminal.
- Lo elegido se guarda en `~/.config/disktui/config` y vuelve la próxima vez.
- Durante la música, `m` vuelve al menú.
- `g` abre el herbario.

También se puede saltar el menú desde la línea de comandos:

| Comando | Qué hace |
| --- | --- |
| `disktui <archivo>` | Reproduce el archivo y lo visualiza |
| `disktui --spotify` | Visualiza lo que suena en la app de Spotify |
| `disktui --apple-music` | Lo mismo con Apple Music (experimental) |
| `disktui --herbario` | Muestra las flores de las canciones que ya escuchaste |
| `disktui --demo` | Animación con señal sintética, sin audio |
| `disktui --diagnostico` | Prueba el modo Spotify paso a paso y dice qué falla |

| Opción | Efecto |
| --- | --- |
| `--lista <escenas>` | En automática, solo estas escenas, separadas por coma: `--lista ruta,bosque,nieve` |
| `--orden <modo>` | Cómo se turnan en automática: `animo` (por defecto), `azar` u `orden` |
| `--en-climax` | En automática, cambia también de escena en los clímax |
| `--escena <nombre>` | `auto` (por defecto: la elige el ánimo), `jardin`, `sistema`, `oceano`, `ciudad`, `fogata`, `tren`, `fondo`, `fuegos`, `cerezos`, `lofi`, `aurora`, `mariposas`, `ruta`, `bosque`, `concierto`, `callejon`, `estanque`, `tormenta`, `nieve`, `globos`, `portada`, `synthwave`, `linternas`, `ventana`, `hiperespacio`, `feria`, `desierto` o `espectro` |
| `--flores <n>` | Flores del jardín, de 1 a 3. Por defecto 3 |
| `--petalos <n>` | Pétalos de la flor principal, de 3 a 12 |
| `--velocidad <x>` | Qué tan rápido crece la escena. `2` = el doble. Por defecto 1 |
| `--mini` | Para un panel chico (tmux): HUD de una línea, una flor, 30 FPS |
| `--caratula` | Muestra la carátula del disco en una esquina |
| `--animo <nombre>` | Fija el clima: `alegre`, `serena`, `nostalgica`, `triste`, `intensa`. Por defecto lo decide la canción |
| `--fps <n>` | Cuadros por segundo. Por defecto 60 |
| `--sin-hud` | Arranca sin el HUD |
| `--sin-tarjeta` | No muestra la tarjeta con el título al empezar cada canción |
| `--letras` | Letras sincronizadas desde LRCLIB |
| `--ahorro` | Gasta menos batería: 30 FPS como máximo |
| `--dormir <minutos>` | Temporizador para dormir: baja el volumen al final y pausa |
| `--reloj` | Empieza con el reloj grande encendido (para dejarlo de fondo) |
| `--filtro <nombre>` | Filtro de imagen: `ninguno`, `crt`, `pelicula`, `sueno`, `noir`, `retro`, `ascii` o `matrix` |
| `--hora-real` | El cielo sigue la hora de tu reloj |
| `--hora <HH:MM>` | Fija la hora del cielo, para probar |
| `--transicion <nombre>` | Entre canciones: `auto` (una distinta cada vez), `fundido`, `mariposas`, `petalos`, `iris`, `ola` o `destellos` |
| `--dispositivo <nombre>` | Modo Spotify: captura desde esa entrada de audio |
| `--global` | Modo Spotify: captura todo el audio del sistema |

| Tecla | Acción |
| --- | --- |
| `?` | Atajos: todas las teclas en un panel sobre la escena (`?` o `Esc` lo cierran) |
| `x` | Sacar de tu lista la escena que se ve (o agregarla, si no estaba) |
| `E` | Fijar la escena que se ve para esta canción: en automática siempre saldrá con esa (`E` otra vez la suelta) |
| `e` | Cambiar de escena: automática, jardín, sistema solar, océano, ciudad, fogata, tren, fondo del mar, fuegos artificiales, cerezos, cuarto lofi, aurora boreal, mariposas, ruta costera, bosque, concierto, callejón, estanque, tormenta, pueblo nevado, globos, portada, synthwave, linternas, ventana con lluvia, hiperespacio, feria, desierto, espectro |
| `←` / `→` | Retroceder / adelantar 10 segundos (archivo, Spotify, Apple Music) |
| `g` | Grabar un GIF de 8 segundos en `~/Pictures/DiskTUI` (`g` otra vez lo corta antes) |
| `v` | Grabar una historia vertical (9:16) con carátula y título: MP4 con sonido si tienes ffmpeg; si no, GIF |
| `c` | Mostrar u ocultar la carátula |
| `t` | Encender o apagar la tarjeta con el título de cada canción |
| `l` | Encender o apagar las letras sincronizadas |
| `k` | Modo karaoke: la línea que suena en grande, al centro |
| `f` | Marcar o desmarcar la canción como favorita |
| `a` | Aleatorio en Spotify o Apple Music (encender o apagar) |
| `r` | Repetir en Spotify (sí o no) o Apple Music (lista, canción, nada) |
| `z` | Temporizador para dormir: 15, 30, 45, 60, 90 minutos o apagado |
| `/` | Cartelera de escenas: todas en vivo, con búsqueda |
| `i` | Filtro de imagen: CRT, película, sueño, noir, retro, ASCII, Matrix o ninguno |
| `j` | Minijuego de ritmo (`←↓↑→` los carriles, `c` calibra, `[` `]` la sincronía, `Esc` sale del juego) |
| `o` | Reloj grande: la hora en dígitos de píxeles sobre la escena. Aparece solo tras 45 s en pausa |
| click | La escena responde donde hiciste click |
| `d` | Panel de detalles: qué entendió de la canción, la fuente de audio y los avisos completos. Con el panel abierto, `1`–`5` corrigen el ánimo y `0` lo devuelve a automático |
| `n` / `p` | Canción siguiente / anterior (Spotify y Apple Music) |
| `s` | Guardar una postal PNG en `~/Pictures/DiskTUI` |
| `w` | Guardar la escena como fondo de pantalla 4K (3840×2160, pixel art, con el filtro puesto) |
| `m` | Volver al menú |
| `espacio` | Pausa |
| `+` / `-` | Volumen |
| `h` | Mostrar u ocultar el HUD |
| `q`, `Esc`, `Ctrl-C` | Salir |

No hace falta acordarse de todo: `?` muestra las teclas por grupos, sobre la escena.

<div align="center"><img src="docs/atajos.png" alt="Panel de atajos" width="70%"></div>

## HUD

```
 ♪ Título — Artista              96 BPM · La menor · nostálgica  │  jardín · vol 80%
              ▂▄▆███████▇▅▃                 ▃▅▇██████████
 ▶ 1:23 ▁▁▁▂▃▅██████████████▇▅▃▂▁▁▁▁▁▁▁▂▃▅▇██████████████▇▅▂▁ 3:45  G▆ M▄ A▂
```

- **Barra de reproducción.** Dibuja la intensidad de toda la canción como una onda. Lo ya
  escuchado va en los colores de la carátula, la posición actual en blanco y lo que falta
  en gris. Los clímax se marcan: más claros si ya pasaron, en color de acento si vienen.
- **Modo archivo:** la onda completa aparece al abrir, porque la canción se pre-analiza.
- **Spotify y demo:** la onda se va dibujando a medida que suena.
- **`G` `M` `A`:** medidores de graves, medios y agudos.
- **Avisos.** Si algo falla (sin señal, volumen 0, sin datos de la canción), arriba a la
  derecha aparece un aviso corto. El detalle completo y la fuente de audio están en el panel
  de la tecla `d`.
- En terminales de menos de 16 filas queda una sola línea. `h` lo oculta entero.

## Cómo entiende la canción

Todo es procesamiento de señal clásico, sin modelos entrenados y en tiempo real. Ver
[`src/features.rs`](src/features.rs) y [`src/mood.rs`](src/mood.rs).

| Qué | Cómo | Para qué |
| --- | --- | --- |
| **Pulso** | Flujo espectral 100 veces por segundo, autocorrelación para el tempo y un peine para la fase. Los graves pesan el triple al fijar la fase, para caer en el bombo y no en el contratiempo | Predice cada golpe: los tallos se mecen al compás y el sol late con él |
| **Tonalidad** | Croma de 12 notas desde una FFT de 8192, comparado con los perfiles de Krumhansl-Kessler de las 24 tonalidades | Mayor o menor |
| **Brillo** | Centroide espectral | Timbre opaco o brillante |
| **Densidad** | Ataques por segundo | Cuánto pasa en la canción |
| **Estéreo** | Energía de cada canal | La flor izquierda oye más el canal izquierdo; la derecha, el derecho |

Con eso se ubica la canción en un plano de dos ejes: **valencia** (triste ↔ alegre; pesan el
modo y el brillo) y **activación** (calmada ↔ enérgica; pesan el tempo y la densidad). Cinco
climas marcan puntos de ese plano y la escena se mezcla entre ellos de forma continua:

| Ánimo | Canción | Clima | Crece |
| --- | --- | --- | --- |
| alegre | mayor, rápida, brillante | día soleado, nubes blancas, mariposas | más rápido |
| serena | mayor, lenta | atardecer naranja, sol bajo | normal |
| nostálgica | intermedia | noche con luna, estrellas y aurora, luciérnagas | normal |
| triste | menor, lenta, opaca | cielo gris, lluvia | más lento |
| intensa | menor, rápida | tormenta, viento, relámpagos en los clímax | más rápido |

En modo archivo el ánimo se conoce al abrir, porque la canción se pre-analiza entera. En
Spotify se va afinando durante los primeros 20 segundos y el clima cambia de a poco. El HUD
muestra lo entendido: `96 BPM · La menor · nostálgica`.

Es una heurística: acierta el carácter general de una canción, no sus matices. Si no te
convence para un tema, `--animo` o la fila *Clima* del menú lo fijan a mano.

### Dentro de la canción

El ánimo es de la canción entera, pero el clima se mueve con cada parte. DiskTUI sigue la
energía de la sección que suena (la intensidad suavizada en unos 5 segundos; un clímax
entra de golpe) y lleva el clima hacia la versión más agitada o más calma del mismo ánimo:

| Canción | Parte suave | Parte fuerte |
| --- | --- | --- |
| de valencia baja (triste, intensa) | lluvia calma | tormenta con viento |
| de valencia alta (alegre, serena) | atardecer | sol pleno |

<div align="center"><img src="docs/secciones.png" alt="Una canción triste y una alegre en su parte suave y en su parte fuerte" width="90%"></div>

El panel de la tecla `d` muestra los dos: `triste (auto) · ahora intensa`.

### Momento del drop

En modo archivo, que conoce los clímax de antemano, la escena se frena y se apaga el último
medio segundo antes de cada uno y lo suelta con un destello. En Spotify no hay aviso previo,
así que queda solo el destello.

### Escena automática

Con la escena en *automática*, cada canción elige también dónde ocurre. Si un ánimo tiene
varias escenas, cada canción se queda siempre con la misma:

| Ánimo | Escena |
| --- | --- |
| alegre | 🌼 jardín al sol, 🎆 fuegos artificiales, 🌸 cerezos, 🦋 mariposas, 🚗 ruta costera, 🌳 bosque, 🐟 estanque, 🎤 concierto, 🎈 globos, 💿 portada, 🚀 hiperespacio, 🎡 feria o 📊 espectro |
| serena | 🔥 fogata al atardecer, 🪼 fondo del mar, 🌸 cerezos, 🌌 aurora boreal, 🦋 mariposas, 🌳 bosque, 🐟 estanque, 🏘️ pueblo nevado, 🎈 globos, 🏮 linternas o 🐪 desierto |
| nostálgica | 🪐 sistema solar, 🚆 tren nocturno, 🎆 fuegos artificiales, 🐈 cuarto lofi, 🌌 aurora boreal, 🚗 ruta costera de noche, 🏮 callejón, 🏘️ pueblo nevado, 💿 portada, 🌇 synthwave, 🏮 linternas, 🌧️ ventana con lluvia, 🎡 feria o 🐪 desierto |
| triste | ⛵ océano con lluvia, 🚆 tren bajo la lluvia, 🐈 cuarto lofi, 🏮 callejón, 🏘️ pueblo nevado, 🏮 linternas o 🌧️ ventana con lluvia |
| intensa | 🌆 ciudad con tormenta, 🚗 ruta costera a toda velocidad, 🎤 concierto, ⛈️ tormenta en alta mar, 🌇 synthwave, 🚀 hiperespacio o 📊 espectro |

La elección se hace una vez por canción, cuando el análisis ya es fiable: de inmediato en
modo archivo, a los ~20 segundos en Spotify. Las escenas se funden una en otra. La tecla
`e` recorre automática y las veintiocho escenas; `/` abre la [cartelera](#cartelera-de-escenas).

### Tu lista de escenas

Si no quieres todas, arma tu lista: en automática, cada canción elige solo entre las que
marcaste. En el menú, la fila *Lista* aparece con la escena en *automática*; Enter abre
las casillas y la vista previa muestra la escena en la que estás parado.

<div align="center"><img src="docs/lista.png" alt="Editor de la lista de escenas" width="70%"></div>

| En el editor | Acción |
| --- | --- |
| `espacio` / Enter | Marcar o desmarcar |
| `↑↓←→` | Moverse entre las escenas |
| `a` | Todas; si ya estaban todas, solo la elegida (para armar desde cero) |
| `o` | Cambiar el orden |
| `c` | Cambiar también en el clímax (encender o apagar) |
| `Esc` | Volver al menú (la lista queda guardada) |

El orden dice cómo se turnan:

| Orden | Cómo elige |
| --- | --- |
| según el ánimo | Entre las de tu lista que le van al ánimo de la canción; si ninguna le va, cualquiera de la lista. Cada canción se queda siempre con la misma |
| al azar | Cualquiera de la lista, sin repetir la anterior. Cambia apenas empieza la canción |
| en orden | Una tras otra, en el orden de la tecla `e`. También cambia apenas empieza la canción |

Mientras suena, `x` saca de la lista la escena que estás viendo y pasa a otra; si
llegaste a una escena con `e` que no está en la lista, `x` la agrega. Desde la línea de
comandos: `--lista ruta,bosque,nieve --orden azar`.

**En el clímax.** Con `c` en el editor (o `--en-climax`), una canción puede pasar por
más de una escena: en cada clímax salta a otra de tu lista, con la transición de la
canción. Entre un cambio y otro pasan al menos 40 segundos, y nunca en los primeros 25
de la canción.

**Una escena para cada canción.** Si una canción tiene que ir siempre en la ruta costera,
ponla en esa escena (con `e`, o esperando a que salga) y aprieta `E`: desde ahí, en
automática, esa canción sale siempre con esa escena, esté o no en tu lista, y sin esperar
el análisis. `E` otra vez la suelta. Se guarda en `escenas.tsv`, junto al herbario.

### Cartelera de escenas

Con tantas escenas, `/` abre una cartelera, como al elegir una película: la escena elegida
en grande y en vivo (con el filtro puesto), con su nombre, de qué se trata, con qué ánimos
sale y si está en tu lista, y abajo un carrusel de miniaturas, también en vivo. `←` `→`
se mueven, Enter la pone y Esc vuelve. Escribir busca, sin importar tildes, en nombres,
descripciones y ánimos: "triste", "lluvia", "neon". En el menú se abre con Enter en la
fila *Escena*.

<div align="center"><img src="docs/cartelera.png" alt="Cartelera de escenas" width="80%"></div>

### Filtros de imagen

`i` cambia el filtro de cualquier escena (también en el menú, fila *Filtro*, o con
`--filtro`). Las postales, los GIF y el fondo 4K salen con el filtro puesto; el karaoke y
el reloj se dibujan después, nítidos.

| Filtro | Cómo se ve |
| --- | --- |
| CRT | Tele de tubo: la imagen se curva, esquinas redondeadas y líneas de barrido |
| película antigua | Sepia, grano, rayas y motas que saltan unas veces por segundo |
| sueño | Las luces se desbordan en un halo suave, colores pastel |
| noir | Blanco y negro con mucho contraste |
| retro | Solo 16 colores, con tramado, como una consola de 8 bits |
| ASCII | La escena hecha de caracteres a color: más tinta (`.:-=+*#%@`) donde hay más luz |
| Matrix | Lluvia verde de katakana y números; lo claro de la escena se ve a través de la lluvia |

<div align="center"><img src="docs/filtros.png" alt="Los filtros sobre la ruta costera" width="80%"></div>

<div align="center"><img src="docs/texto.png" alt="Filtros ASCII (feria) y Matrix (ciudad)" width="90%"></div>

Salvo la lluvia de Matrix, ninguno parpadea cuadro a cuadro: el grano es fijo y lo que se
mueve es poco, así que no encarecen la terminal (el retro incluso la alivia: manda un
tercio). En las imágenes, los filtros de texto usan la fuente de mapa de bits, que no tiene
katakana: la lluvia sale con letras y números.

### Minijuego de ritmo

`j` abre un juego encima de la escena: flechas que caen en cuatro carriles al compás de
la canción, y hay que apretar `←` `↓` `↑` `→` cuando llegan a la línea. Las notas salen
del pulso que el análisis ya predice: más cuando la canción va intensa, menos en la calma,
dobles en el clímax.

- *¡perfecto!*, *¡bien!* o *justo* según la puntería (50, 100 y 160 ms); el combo
  multiplica el puntaje.
- Cada canción guarda su récord (`puntajes.tsv`, junto al herbario). Al cambiar de canción
  queda el resumen unos segundos.
- **Calibración** (`c`): las notas se van y queda un círculo que late en el pulso.
  Se toca `espacio` (o una flecha) al compás que se oye, 16 veces; abajo se ve dónde cae
  cada toque, antes o después del golpe. La mediana queda como sincronía, guardada. Si los
  toques salen muy disparejos, no cambia nada y pide intentar de nuevo.
- Para ajustar a mano, `[` y `]` corren la sincronía de a 10 ms; también queda guardada.
- Jugando, las flechas son del juego (no adelantan la canción) y `Esc` sale del juego, no
  del programa.

<div align="center"><img src="docs/minijuego.png" alt="Minijuego de ritmo sobre el bosque" width="80%"></div>

### Click en la escena

Con el mouse, un click hace que la escena responda donde lo hiciste:

| Escena | Click |
| --- | --- |
| jardín | de día llega una mariposa; de noche, una luciérnaga que destella |
| fuegos artificiales, ciudad | un fuego artificial estalla ahí |
| cerezos | una nube de pétalos |
| océano | salta un pez |
| sistema solar, aurora boreal | un cometa o una estrella fugaz |
| fondo del mar | burbujas |
| fogata | la avivas: una lluvia de chispas |
| tren nocturno | pasa un pueblo iluminado |
| cuarto lofi | una nota musical flota |
| mariposas | una bandada despega desde ahí |
| ruta costera | cruza una bandada de gaviotas |
| bosque | todo florece un momento y salen pétalos |
| concierto | una lluvia de confeti |
| callejón | una onda en el charco |
| estanque | una onda, y los peces van hacia ahí como si les tiraran comida |
| tormenta | cae un rayo ahí |
| pueblo nevado | se enciende la casa entera y se levanta un remolino de nieve |
| globos | despega un globo nuevo desde ahí |
| portada | un brillo cruza la carátula y salen motas de sus colores |
| synthwave | en el cielo, una estrella fugaz; en el piso, la cuadrícula cambia de color |
| linternas | suelta una linterna: al cielo, o a flotar si es sobre el lago |
| ventana con lluvia | limpia el vidrio empañado con un círculo, que se vuelve a empañar |
| hiperespacio | un acelerón y un anillo de luz |
| feria | challa desde ahí, y otro juego de luces |
| desierto | una estrella fugaz |
| espectro | cambia entre barras y radial |

### Tarjeta de la canción

Al empezar cada canción aparece unos segundos su título y artista en grande, y se
desvanece. `t` la apaga o enciende, `--sin-tarjeta` arranca sin ella, y en el menú queda
guardada en la fila *Tarjeta*.

### Batería

Dibujar la escena cuesta poco (1–2 ms por cuadro); lo que gasta es que la terminal redibuje
toda la pantalla 60 veces por segundo. Por eso, en pausa o en la pantalla de espera baja a
15 FPS, y la fila *Energía* del menú decide el resto:

| Energía | Qué hace |
| --- | --- |
| ahorra con batería (por defecto) | 60 FPS enchufado, 30 con batería (macOS y Linux) |
| siempre fluida | 60 FPS siempre, salvo en pausa |
| ahorro | 30 FPS siempre (`--ahorro`) |

Además, los cambios de color tan chicos que no se notan (el cielo que se aclara de a poco,
un brillo que late apenas) no se mandan a la terminal: en promedio viaja menos de la mitad
de los datos por cuadro. El panel de detalles (`d`) muestra la fila *rendimiento*: los FPS
de ahora, cuánto de la pantalla cambia por cuadro y si anda con batería. Las mediciones están en los tests ignorados `bench_scenes`,
`bench_terminal` y `bench_analysis` (`cargo test --release bench -- --ignored --nocapture`).

### Temporizador para dormir

`z` recorre 15, 30, 45, 60 y 90 minutos (y apagado), o `--dormir 30` al abrir. El HUD
muestra ☾ con los minutos que faltan. En los últimos minutos baja de a poco el volumen de
Spotify o Apple Music y la escena se va haciendo de noche; al final pausa y deja el volumen
como estaba. En Windows solo pausa al final: el volumen de la app no se puede fijar desde
afuera.

### Letras sincronizadas

Con la tecla `l`, la fila *Letras* del menú o `--letras`, la letra de lo que suena aparece
abajo (arriba en el cuarto lofi, para no tapar el tocadiscos), línea por línea, siguiendo la posición de la canción en Spotify. La línea actual se
ilumina mientras se canta y la siguiente espera debajo.

Las letras vienen de [LRCLIB](https://lrclib.net), una base de letras libre que no pide
cuenta. Vienen apagadas porque es una consulta a internet: solo se mandan artista, título y
duración. Cada letra queda guardada en `letras/`, junto al herbario, y no se vuelve a pedir.
Si una canción no tiene letra, o la quieres corregir, deja ahí un `.lrc` propio con el
nombre `Artista - Título.lrc`.

Con `k` entra el **modo karaoke**: la línea que suena aparece en grande al centro de la
escena, con letras de píxeles que se van llenando de color mientras se canta, y la
siguiente espera debajo en chico. Si las letras estaban apagadas, `k` las enciende. La
letra nunca mueve la escena: solo se dibuja encima.

### Cielo según tu reloj

Con *Cielo: la hora de tu reloj* en el menú (o `--hora-real`), el cielo sigue la hora
real: de noche hay luna y estrellas aunque la canción sea alegre, y al atardecer el cielo
se pone naranja. El ánimo sigue decidiendo el clima: nubes, lluvia, viento y tormenta.
Los fuegos artificiales, la aurora y el cuarto lofi son siempre de noche.

`--hora 19:30` fija una hora para ver cómo queda.

### Transiciones

Entre canción y canción, la escena nueva entra con una transición. En *automática* (el
valor por defecto) cada canción trae una distinta y nunca repite la anterior:

<div align="center"><img src="docs/transiciones.gif" alt="Las seis transiciones" width="80%"></div>

| Transición | Cómo entra la escena nueva |
| --- | --- |
| mariposas | una bandada cruza en diagonal hacia arriba y la va descubriendo |
| pétalos | cae una cortina de pétalos de arriba abajo |
| iris | un círculo que se abre, con un anillo de luz en el borde |
| ola | una ola barre la pantalla de izquierda a derecha |
| destellos | se disuelve en cuadritos que brillan al cambiar |
| fundido | se funde con la anterior, sin adornos |

Se elige en el menú (fila *Transición*) o con `--transicion <nombre>`. Cuando la escena
automática cambia de escena dentro de una canción, usa la misma transición.

Con Spotify, la transición empieza justo cuando termina la canción, sin esperar a que la
app avise de la siguiente.

### Cuando se equivoca

La tecla `d` abre un panel con lo que DiskTUI midió: valencia, activación, tempo, tonalidad
y la confianza de cada uno, más la fuente de audio y los avisos completos. Con el panel
abierto, `1` a `5` fijan el ánimo de **esa canción** y `0` lo devuelve a automático. La
corrección se recuerda para la próxima vez que suene.

Las correcciones quedan en `~/.local/share/disktui/animos.tsv`, junto a lo que el análisis
había medido. Ese archivo es la base para calibrar la heurística con música real.

## Flor única y herbario

Cada canción da su propia flor. El **tempo** fija el número de pétalos (de 5 a 9), el
**modo** su forma (redondos en mayor, puntiagudos en menor), la **energía** el tamaño y la
cantidad de capas, y la **tónica** corre un poco el tono del color de la carátula. La misma
canción da siempre la misma flor.

Cuando escuchas al menos el 60% de una canción, su flor queda guardada. `disktui --herbario`
(o `g` en el menú) muestra la colección:

<div align="center"><img src="docs/herbario.png" alt="Herbario" width="80%"></div>

Arriba, un resumen de la semana: cuántas flores, el ánimo más escuchado y el BPM promedio.

**Favoritas.** Mientras suena una canción, `f` la marca como favorita (la nota del HUD se
vuelve ★) y otra vez la desmarca. En el herbario las favoritas llevan ★ y la tecla `f`
muestra solo esas. Quedan en `favoritas.tsv`, junto al herbario.

**Resumen de lo que escuchas.** En el herbario, `r` abre tu resumen de la semana, el mes o
desde siempre (←→ para cambiar): cuántas canciones, los artistas que más sonaron, cómo se
repartió el ánimo, el tempo promedio, la tonalidad más escuchada, la canción más repetida y
el día con más música. `p` lo guarda como imagen para compartir:

<div align="center"><img src="docs/resumen.png" alt="Resumen del mes" width="60%"></div>

**Wrapped.** En el resumen, `w` arma un video vertical (9:16) para historias: una tarjeta
tras otra sobre escenas animadas, con las rayitas de las historias arriba (MP4 con ffmpeg,
si no, GIF). Cuántas
canciones (el número cuenta hacia arriba), tus artistas, tu ánimo, la más repetida con el
tempo y la tonalidad, el día con más música y un cierre. Las tarjetas sin datos se saltan.

<div align="center"><img src="docs/wrapped.png" alt="Tarjetas del wrapped" width="90%"></div>

La tecla `p` guarda un **póster** PNG con todas las flores, su título, artista y fecha:

<div align="center"><img src="docs/poster.png" alt="Póster del herbario" width="60%"></div>

## Compartir

Todo queda en `~/Pictures/DiskTUI`:

| Tecla | Qué guarda |
| --- | --- |
| `s` | La escena del momento como PNG |
| `g` | 8 segundos de la escena como GIF |
| `v` | 8 segundos en vertical (9:16) con carátula, título y artista abajo, para historias: MP4 con sonido |
| `w` | Fondo de pantalla 4K: la escena que suena en 3840×2160, sin textos encima |
| `p` en el herbario | Póster con todas las flores |
| `w` en el resumen del herbario | Wrapped: video vertical con tus tarjetas de la semana, el mes o todo |

**Videos.** Con [ffmpeg](https://ffmpeg.org) instalado, la historia y el wrapped salen en
MP4 de 1080×1920 (H.264), que es lo que piden Instagram y compañía: los GIF ahí no se
animan. La historia va a 30 cuadros por segundo con el audio que estaba sonando, en
estéreo, tomado de la misma fuente que analiza la escena (el archivo o la app); va 40 ms
adelantado, que es lo que tarda la escena en reaccionar. El wrapped va sin sonido: la
música se la pones en la app. Sin ffmpeg, los dos salen en GIF como siempre.

Si la canción termina o sales a mitad de una grabación, se guarda igual con lo grabado
hasta ahí.

Con las letras encendidas, la postal y el GIF llevan de subtítulo la línea que sonaba,
entre comillas, en una franja oscura abajo. En el GIF el subtítulo cambia con la canción.

## Qué mueve cada cosa

Cada escena traduce las mismas señales a su manera.

<details>
<summary><b>🌱 Jardín y 🪐 Sistema solar</b></summary>

| Señal | 🌱 Jardín | 🪐 Sistema solar |
| --- | --- | --- |
| Avance de la canción | Altura del tallo; llega arriba pasada la mitad | Estrellas (0–20%), sol (5–20%), planetas (20–68%) |
| Graves, 20–250 Hz | Aceleran el crecimiento, mecen el tallo, ondas en la tierra | El sol late |
| Bombo | Brota una hoja, sube un pulso de luz | Una onda sale del sol e ilumina las órbitas |
| Medios, 250–4000 Hz | Abren la flor y la hacen girar | Los planetas giran más rápido |
| Agudos, 4–20 kHz | Tamaño de la flor, polen | Las estrellas titilan |
| Platillo | Chispas, destella una luciérnaga | Nace una estrella, otra destella, a veces cruza un cometa |
| Volumen | Resplandor de la flor, halo de la luna | Corona del sol |
| Intensidad | Aurora en el cielo, brillo del fondo, polen, luciérnagas | Nebulosas, largo de las estelas, velocidad |
| **Clímax** | La flor se abre de golpe y suelta pétalos y chispas | Onda de choque y lluvia de cometas |
| Carátula | Pétalos, pistilo y tallo | Sol, planetas y nebulosas |
| Pulso | Vaivén de los tallos, latido de las flores | Latido del sol |
| Ánimo | Cielo, clima y velocidad de crecimiento | Espacio frío o cálido, velocidad de las órbitas; lluvia de estrellas si es triste, erupciones del sol si es intensa |
| Cambio de sección | Ráfaga de viento | — |

</details>

<details>
<summary><b>⛵ Océano</b></summary>

Un velero zarpa al empezar la canción y llega al faro cuando termina.

| Señal | Qué hace |
| --- | --- |
| Avance de la canción | El velero cruza el mar; las velas se despliegan al zarpar |
| Graves | Levantan el oleaje y mecen el velero |
| Bombo | Espuma en la proa |
| Agudos | Destellos en el agua |
| Pulso | Hincha las velas, hace latir el faro y el farol del mástil |
| **Clímax** | Salta un cardumen de peces |
| Cambio de sección | Salta un pez |
| Ánimo | El mismo clima del jardín: sol, atardecer, luna, lluvia o tormenta, con su reflejo en el agua. Con tormenta el mar se pica |
| Carátula | Velas, franjas del faro y banderín |

</details>

<details>
<summary><b>🌆 Ciudad</b></summary>

| Señal | Qué hace |
| --- | --- |
| Avance de la canción | Los edificios suben de a uno; la ciudad queda completa pasada la mitad |
| Graves, medios, agudos | Brillo de las ventanas de los pisos bajos, medios y altos |
| Intensidad | Cuántas ventanas hay encendidas |
| Platillo | Ventanas que se prenden y apagan |
| Pulso | Balizas rojas de las antenas, latido de las ventanas |
| Volumen y tempo | Velocidad del tránsito |
| **Clímax** | Fuegos artificiales |
| Cambio de sección | Un fuego artificial suelto |
| Ánimo | El mismo clima del jardín; con lluvia la calle se moja |
| Canción nueva | La ciudad se hunde y se arma otra distinta |

</details>

<details>
<summary><b>🔥 Fogata</b></summary>

| Señal | Qué hace |
| --- | --- |
| Avance de la canción | El fuego prende al empezar y queda en brasas al final |
| Graves e intensidad | Altura de las llamas |
| Agudos y platillo | Chispas |
| Bombo | Avivan el fuego un instante |
| Pulso | La luz del fuego late sobre los pinos, la carpa y el pasto |
| **Clímax** | Llamarada y una nube de chispas |
| Ánimo | El mismo clima del jardín; el viento inclina las llamas y se lleva el humo |
| Carátula | Color de las llamas y de la carpa |

</details>

<details>
<summary><b>🚆 Tren nocturno</b></summary>

| Señal | Qué hace |
| --- | --- |
| Avance de la canción | El tren sale al empezar y frena en una estación al final |
| Tempo e intensidad | Velocidad del tren y del paisaje |
| Pulso | Un poste del tendido cruza el centro de la ventana en cada golpe; sus aisladores brillan |
| Medios | Luz de las casas a lo lejos |
| **Clímax** | Pasa un pueblo iluminado |
| Ánimo | El mismo clima del jardín, visto por la ventana |
| Canción nueva | El vidrio se empaña y el viaje vuelve a empezar |

</details>

<details>
<summary><b>🪼 Fondo del mar</b></summary>

| Señal | Qué hace |
| --- | --- |
| Avance de la canción | Van apareciendo medusas, hasta seis |
| Bombo | Las medusas se contraen y se impulsan hacia arriba |
| Agudos y platillo | Burbujas |
| Pulso y volumen | Vaivén de las algas |
| **Clímax** | Todo se enciende con bioluminiscencia y cruza un cardumen |
| Ánimo | De día entran rayos de luz y las cáusticas se corren por la arena; de noche solo brillan los animales y las puntas de las anémonas, con el pulso; con tormenta, la superficie se agita |
| Carátula | Color de las medusas y de los corales |

</details>

<details>
<summary><b>🎆 Fuegos artificiales</b></summary>

| Señal | Qué hace |
| --- | --- |
| Avance de la canción | Pocos fuegos al empezar; en el último 10%, el gran final |
| Pulso e intensidad | Lanzamientos: más seguidos cuanto más intensa la canción |
| Bombo | Fuegos chicos |
| Agudos | Más chispas que crepitan al apagarse |
| **Clímax** | Una tanda de cinco fuegos grandes |
| Cambio de sección | Un anillo |
| Pulso | Los farolitos se mecen y laten |
| Ánimo | Siempre de noche; con ánimos de día queda un resto de crepúsculo. La lluvia y el viento son los del jardín |
| Carátula | Colores de los fuegos y de los farolitos |

</details>

<details>
<summary><b>⛈️ Tormenta en alta mar</b></summary>

| Señal | Qué hace |
| --- | --- |
| Graves e intensidad | La altura de las olas: con calma el mar se mece, con fuerza se levanta |
| Tempo | Qué tan rápido avanzan las olas |
| Pulso | Salpicaduras de espuma desde las crestas |
| Bombo fuerte | A veces, un relámpago |
| **Clímax** | Siempre un relámpago que ilumina todo |
| Canción nueva | Un trueno de bienvenida |
| Pendiente de la ola | El barco sube, baja y se inclina con ella |

</details>

<details>
<summary><b>🏘️ Pueblo nevado</b></summary>

| Señal | Qué hace |
| --- | --- |
| Avance de la canción | Se encienden cada vez más ventanas, y la nieve se junta en techos y suelo |
| Pulso | Alguna ventana titila |
| Intensidad | Cae más nieve |
| **Clímax** | Suena la campana: brilla el campanario y salen ondas |
| Volumen | Las ventanas y los faroles brillan un poco más |
| Viento | Hacia dónde va el humo de las chimeneas y la nieve |

</details>

<details>
<summary><b>🎈 Globos</b></summary>

| Señal | Qué hace |
| --- | --- |
| Pulso | Un globo enciende el quemador y sube un poco |
| **Clímax** | Encienden todos a la vez |
| Avance de la canción | Todos van ganando altura |
| Viento | Los lleva de lado; al salir por un borde vuelven por el otro |
| Carátula | Los colores de dos de los globos |

</details>

<details>
<summary><b>💿 Portada</b></summary>

| Señal | Qué hace |
| --- | --- |
| Canción nueva | La carátula aparece pixelada y se enfoca en un par de segundos |
| Intensidad | Qué tan fina se ve: el coro la enfoca, el verso la vuelve más gruesa |
| Bombo | El halo alrededor late |
| Pulso | Salen motas con los colores del borde de la carátula |
| **Clímax** y cambios de sección | Un brillo la cruza en diagonal |
| Graves, medios y agudos | Las barras de abajo, de izquierda a derecha |
| Sin carátula | Un vinilo que gira, con los colores de la paleta |

</details>

<details>
<summary><b>🌇 Synthwave</b></summary>

| Señal | Qué hace |
| --- | --- |
| Tempo e intensidad | Qué tan rápido corre la cuadrícula hacia ti |
| Pulso | Las líneas de la cuadrícula y el borde de los cerros se encienden |
| Cambio de sección | La cuadrícula pasa de cian a magenta, o al revés |
| **Clímax** | El cielo destella, cambia el color y cruzan estrellas fugaces |
| Graves | Las palmeras se mecen |

</details>

<details>
<summary><b>🏮 Linternas</b></summary>

| Señal | Qué hace |
| --- | --- |
| Pulso | Sale una linterna desde la orilla (más seguido si la canción es intensa) |
| Avance de la canción | Salen cada vez más: el cielo se va llenando |
| **Clímax** | Una tanda grande de linternas a la vez |
| Tiempo | Cada linterna sube, se aleja y se achica hasta parecer una estrella |
| Viento | Hacia dónde derivan las linternas y los farolitos del lago |
| Canción nueva | Farolitos nuevos flotando en el lago |

Siempre es de noche, aunque el resto de las escenas siga el ánimo o la hora.

</details>

<details>
<summary><b>🌧️ Ventana con lluvia</b></summary>

| Señal | Qué hace |
| --- | --- |
| Pulso | Una gota empieza a resbalar, a tirones, y deja un surco limpio |
| Intensidad | Más gotas, y más lluvia afuera |
| Graves | Las luces de la ciudad respiran |
| Avance de la canción | El vidrio se va empañando |
| Volumen | La vela tiembla y alumbra más |
| **Clímax** | Un relámpago afuera y varias gotas a la vez |

</details>

<details>
<summary><b>🚀 Hiperespacio</b></summary>

| Señal | Qué hace |
| --- | --- |
| Tempo e intensidad | La velocidad: rayas más largas mientras más rápido, y el indicador del tablero sube de verde a rojo |
| Bombo | Un empujón |
| Pulso | Un anillo de luz que viene hacia la nave; el radar lo marca con un punto que se acerca al centro |
| Cambio de sección | El túnel cambia de color |
| **Clímax** | El salto: destello blanco y rayas larguísimas |
| Graves, medios, agudos | Las tres filas de luces del tablero |
| Balance estéreo | Hacia dónde gira la vista |

</details>

<details>
<summary><b>🎡 Feria</b></summary>

| Señal | Qué hace |
| --- | --- |
| Intensidad y tempo | Qué tan rápido gira la rueda |
| Pulso | Las luces avanzan, se alternan o destellan según el juego |
| Cambio de sección | Otro juego de luces: persecución, alternadas, arcoíris o destellos |
| **Clímax** | Todas las ampolletas encendidas y lluvia de challa |
| Fase del pulso | Los caballitos del carrusel suben y bajan; la gente salta |

</details>

<details>
<summary><b>🐪 Desierto</b></summary>

| Señal | Qué hace |
| --- | --- |
| Tempo | El paso de la caravana; las patas se mueven al compás |
| Avance de la canción | La vía láctea gira de a poco |
| **Clímax** | La vía láctea brilla más y cruzan estrellas fugaces |
| Pulso | A veces, una estrella fugaz |
| Volumen | La luz de la carpa |

</details>

<details>
<summary><b>📊 Espectro</b></summary>

El análisis entrega, además de las bandas de siempre, un espectro de 32 bandas
logarítmicas (45 Hz a 16 kHz, en decibeles, con +3,5 dB por octava para compensar que la
música pierde energía hacia los agudos) y la forma de onda de los últimos ~23 ms. El techo
se ajusta solo: sube al instante y baja 4 dB por segundo, así que las partes suaves también
llenan las barras y el silencio queda vacío.

| Señal | Qué hace |
| --- | --- |
| Espectro | Cada barra, una banda: suben al instante y caen con gravedad |
| Picos | La tapita se queda arriba casi medio segundo y después cae, cada vez más rápido |
| Forma de onda | El osciloscopio. Se dispara en un cruce por cero de subida (de la señal suavizada), como uno de verdad, para que la línea no tiemble |
| Bombo | En modo radial, el círculo del centro late |
| Cambio de sección | Pasa de barras a radial o al revés (como mucho una vez cada 24 s), con un círculo que se abre desde el centro |
| **Clímax** | Las barras destellan y cambia de modo |

En modo radial, el espectro va reflejado a los dos lados (graves arriba, agudos abajo) y el
osciloscopio se enrolla en un anillo alrededor del centro.

</details>

## Cómo detecta los clímax

Las tres bandas se normalizan cuadro a cuadro, así que por sí solas no distinguen un verso
de un coro. Para eso hay una señal aparte, la **intensidad**, que mide el volumen real en
decibeles a escala de canción.

- **Modo archivo: mira el futuro.** Al abrir, un hilo decodifica la canción completa (menos
  de un segundo), mide el volumen cada 0,25 s y lo ubica entre los percentiles 15 y 92 de
  la propia canción. Un clímax es un pasaje que sube sobre 0,72, se sostiene al menos 5 s y
  viene de uno más tranquilo. El instante exacto se afina buscando el mayor salto de
  volumen alrededor. Ver [`src/structure.rs`](src/structure.rs).
- **Modo Spotify: tiempo real.** No hay futuro que mirar. Se comparan dos promedios del
  volumen, uno rápido (~1 s) y uno lento (~18 s). Cuando el rápido salta más de 3 dB sobre
  el lento, cerca del máximo visto hasta ahora, es un clímax. Ver `Dynamics` en
  [`src/analysis.rs`](src/analysis.rs).

## Modo Spotify

```sh
disktui --spotify
```

Abre la app de escritorio de Spotify y pon música antes de lanzarlo.

- **Audio.** Spotify no entrega muestras de audio a terceros, así que se captura lo que
  suena. Al arrancar se prueban tres métodos, un segundo cada uno, y queda el primero con
  señal: dos variantes de tap de Core Audio sobre los procesos de Spotify (solo esa app) y,
  si ninguna sirve, todo el audio del sistema.
- **Título, posición y carátula.** Se leen por AppleScript desde la app. Sin Web API, sin
  OAuth, sin credenciales.
- **Cambio de canción.** La escena se deshace y nace otra con la paleta de la nueva
  carátula: las flores se marchitan, el sistema solar colapsa hacia el sol.

macOS pide dos permisos la primera vez, a nombre de tu terminal: controlar Spotify
(Automatización) y grabar el audio del sistema.

<details>
<summary><b>Si algo no funciona</b></summary>

Con música sonando en Spotify:

```sh
disktui --diagnostico
```

Tarda unos 10 segundos y deja el reporte en `disktui-diagnostico.txt`. Qué hacer según el
resultado:

1. **El título dice `Sin datos de Spotify` o `[1]` da ERROR.** Falta el permiso de
   Automatización: Ajustes del Sistema → Privacidad y seguridad → Automatización → tu
   terminal → Spotify. Sin esto no hay título, carátula ni cambio de canción. El panel de
   la tecla `d` muestra el error exacto de AppleScript.
2. **`[3]` dice SILENCIO en todos.** Falta el permiso de audio: Ajustes del Sistema →
   Privacidad y seguridad → Grabación de pantalla y audio del sistema → sección de solo
   audio del sistema. Agrega tu terminal con `+`, actívala, ciérrala por completo y
   reábrela.
3. **Solo "audio global" da OK.** Funciona, pero captura todo lo que suena en el Mac.
4. **Nada da OK con los permisos puestos.** Instala
   [BlackHole](https://github.com/ExistentialAudio/BlackHole), crea un dispositivo de
   salida múltiple (parlantes + BlackHole) en Configuración de Audio MIDI y usa
   `disktui --spotify --dispositivo BlackHole`.

`--global` se salta los taps por app. `cargo build --no-default-features` compila sin ellos.

</details>

## Arquitectura

```mermaid
flowchart LR
    subgraph audio["Hilo de audio"]
        D[Decoder / captura] --> T[Tap]
        T --> P[Parlantes]
    end
    subgraph fft["Hilo de análisis"]
        Q[Cola a tiempo real] --> F[FFT 2048 + Hann]
        F --> B[3 bandas, golpes, intensidad]
    end
    subgraph tui["Hilo principal"]
        S[Escenas] --> R[ratatui · 60 FPS]
    end
    T -- "ring buffer sin bloqueo" --> Q
    B -- "mpsc" --> S
    M[Pre-análisis de la canción] -. "clímax" .-> S
    C[Carátula → k-means] -. "paleta" .-> S
```

- **Tap.** Un adaptador sobre el `Source` de rodio. Deja pasar el audio intacto y copia una
  mezcla mono a un ring buffer. Rodio pide las muestras justo antes de reproducirlas, así
  que el análisis queda sincronizado con lo que suena.
- **Hilo de análisis.** Consume el ring a ritmo de tiempo real aunque el audio llegue en
  bloques. Aplica ventana de Hann, FFT real y suma la energía por banda.
- **Normalización adaptativa.** Cada banda se divide por su pico reciente, que decae en
  unos 8 segundos. Así una canción baja y una fuerte se ven parecido, y los agudos, que
  traen mucha menos energía que los graves, también mueven la escena.
- **Render en tres capas** sobre la misma grilla: píxeles de media celda (`▀`, color
  completo) para fondo, resplandor, pétalos, sol, planetas, órbitas y cometas; Braille para
  tallos, hojas, zarcillos y pasto; glifos (`• ✦ ✧ ❀ ✿ ❁ ░▒▓█`) para polen, estrellas y
  tierra.
- **Pixel art.** Jardín, fogata, sistema solar, fondo del mar, aurora boreal, bosque,
  tormenta, desierto, pueblo nevado, océano, synthwave, callejón, hiperespacio y ciudad
  siguen el método de [pixelcore](https://github.com/xikhar/pixelcore) (la skill está en
  `.claude/skills/pixelcore`): planos con neblina, rampas de pocos tonos por material, una
  luz con causa que sube escalones enteros (el fuego, el sol, la superficie del mar, los
  letreros de neón), grupos de px en vez de puntos sueltos, colores a escalones fijos y lo
  que se anima a saltos, 8 por segundo. Las líneas finas (la cuadrícula del synthwave, las
  juntas del callejón) salen de un px justo y se simplifican con la distancia: donde
  quedarían muy juntas, una de cada dos o ninguna. De paso pesan menos en la terminal: el
  jardín y el sistema solar bajaron de unos 38 KB a 10–12 KB por cuadro. Casi todas las demás pasaron por un pase más liviano: el cielo en
  franjas con el clima en modo pixel y todo el cuadro a escalones fijos de color. Quedan
  como estaban la portada (es la carátula) y las que ya se veían así: feria, espectro y
  fuegos artificiales.
- **Flor.** Rosa polar por capas, `r(θ) = |cos(n·θ/2)|^p`. El exponente baja al abrirse.
  Una muestra por px, cuatro tonos del centro a la punta y los valles un tono más oscuros.
  Las semillas del centro siguen una espiral de Fibonacci.
- **Planetas.** Esferas con la luz del sol en cuatro escalones y un px de brillo en el
  borde que lo mira. Giran según Kepler: los de adentro, más rápido.

<details>
<summary><b>Mapa del código</b></summary>

| Archivo | Contenido |
| --- | --- |
| `src/main.rs` | Argumentos, bucle principal, teclado |
| `src/analysis.rs` | FFT, bandas, golpes, intensidad en tiempo real, hilo de análisis |
| `src/features.rs` | Pulso, tonalidad, brillo, densidad y ánimo |
| `src/mood.rs` | Del ánimo al clima |
| `src/structure.rs` | Pre-análisis del archivo: intensidad, clímax, secciones y perfil de toda la canción |
| `src/audio.rs` | Modo archivo: rodio y el tap |
| `src/spotify.rs` | Spotify y Apple Music: AppleScript y carátula |
| `src/capture.rs` | Captura de audio con cpal y orden de respaldos |
| `src/tap_macos.rs` | Tap de Core Audio por proceso |
| `src/diagnose.rs` | Diagnóstico del modo Spotify |
| `src/demo.rs` | Señal sintética |
| `src/session.rs` | Interfaz común de las fuentes de audio |
| `src/scene.rs` | Interfaz común de las escenas |
| `src/garden.rs`, `src/plant.rs`, `src/render.rs` | Escena jardín |
| `src/scenery.rs` | Ambiente del jardín: aurora, luna, cerros, flores silvestres, luciérnagas, mariposas |
| `src/playlist.rs` | Lista de escenas de la automática: cuáles y en qué orden |
| `src/menu.rs` | Menú de inicio y configuración guardada |
| `src/ocean.rs` | Escena océano: mar, velero y faro |
| `src/city.rs` | Escena ciudad: edificios, ventanas y fuegos artificiales |
| `src/campfire.rs` | Escena fogata: un claro del bosque con fuego, carpa, humo y chispas |
| `src/train.rs` | Escena tren nocturno: paisaje, postes y estación |
| `src/reef.rs` | Escena fondo del mar: medusas, corales, rocas, algas y burbujas |
| `src/fireworks.rs` | Escena fuegos artificiales: cohetes, estallidos, lago y farolitos |
| `src/sakura.rs` | Escena cerezos: árbol en flor, pétalos, montaña y faroles |
| `src/lofi.rs` | Escena cuarto lofi: ventana con lluvia, gato, lámpara y tocadiscos |
| `src/aurora.rs` | Escena aurora boreal: cortinas de luz, lago helado y cabaña |
| `src/meadow.rs` | Escena mariposas: pradera y migración en diagonal |
| `src/favorites.rs` | Canciones favoritas |
| `src/transition.rs` | Transiciones entre canciones |
| `src/lyrics.rs` | Letras sincronizadas: LRC, LRCLIB y caché |
| `src/power.rs` | Ahorro de batería: FPS según pausa y batería |
| `src/steady.rs` | No manda a la terminal los cambios de color que no se notan |
| `src/coast.rs` | Escena ruta costera: auto, mar, faroles y gaviotas |
| `src/forest.rs` | Escena bosque: árboles que crecen y florecen |
| `src/concert.rs` | Escena concierto: pantalla LED, luces, parlantes y público |
| `src/alley.rs` | Escena callejón: perspectiva, neón, reflejos en el suelo mojado |
| `src/koi.rs` | Escena estanque: kois, nenúfares y ondas |
| `src/storm.rs` | Escena tormenta: barco, olas, relámpagos y faro |
| `src/snow.rs` | Escena pueblo nevado: casas, iglesia, nieve y humo |
| `src/window.rs` | Escena ventana con lluvia: bokeh, gotas que resbalan, vidrio empañado |
| `src/warp.rs` | Escena hiperespacio: estrellas en 3D, anillos y la cabina |
| `src/fair.rs` | Escena feria: rueda de la fortuna, juegos de luces, carrusel |
| `src/desert.rs` | Escena desierto: vía láctea con ruido de valores, dunas y caravana |
| `src/spectrum.rs` | Escena espectro: barras con tapitas, modo radial y osciloscopio |
| `src/shortcuts.rs` | Panel de atajos (tecla `?`) |
| `src/wrapped.rs` | Wrapped: el resumen como video vertical de tarjetas |
| `src/video.rs` | Videos MP4 con ffmpeg: cuadros por un tubo, después el audio |
| `src/clip.rs` | Los últimos segundos de audio en estéreo, para los videos |
| `src/gallery.rs` | Cartelera de escenas (tecla `/`) |
| `src/filter.rs` | Filtros de imagen (tecla `i`), incluidos ASCII y Matrix |
| `src/rhythm.rs` | Minijuego de ritmo (tecla `j`) y récords |
| `src/synth.rs` | Escena synthwave: sol a franjas, cerros y cuadrícula de neón en perspectiva |
| `src/lanterns.rs` | Escena linternas: linternas que suben y se alejan, lago con reflejos |
| `src/bigclock.rs` | Reloj grande (tecla `o`) |
| `src/album.rs` | Escena portada: la carátula en pixel art, con halo, reflejo y barras |
| `src/pins.rs` | Escenas fijadas por canción (tecla `E`) |
| `src/balloons.rs` | Escena globos: globos aerostáticos sobre un valle de cultivos |
| `src/karaoke.rs` | Modo karaoke: la línea en letras grandes que se llenan al cantarse |
| `src/sleep.rs` | Temporizador para dormir |
| `src/summary.rs` | Resumen de lo que escuchas (pantalla y póster) |
| `src/moment.rs` | El momento del drop |
| `src/idle.rs` | Pantalla de espera |
| `src/poster.rs` | Póster del herbario y resumen de la semana |
| `src/text.rs` | Texto dentro de imágenes |
| `src/stage.rs` | Todas las escenas juntas: avanzan a la vez |
| `src/tuning.rs` | Correcciones de ánimo por canción |
| `src/herbarium.rs` | Herbario: guardado y vista de la colección |
| `src/postcard.rs` | Postal PNG, fondo de pantalla 4K y grabación en GIF |
| `src/cosmos.rs` | Escena sistema solar |
| `src/canvas.rs` | Lienzo de tres capas |
| `src/palette.rs` | Paleta desde la carátula |
| `src/meta.rs` | Etiquetas y carátula embebida |
| `src/ui.rs` | HUD y barra de reproducción |
| `src/color.rs` | Color RGB, HSL, respaldo a 256 colores |

</details>

## Tests

```sh
cargo test
```

Cubren la FFT por banda, bombos, clímax (en tiempo real y pre-analizado), el crecimiento del
jardín, el orden de aparición del sistema solar, la paleta, el lienzo, cada escena, el
espectro y el osciloscopio, los filtros (también los de texto), la cartelera, el minijuego
y su calibración, y el wrapped. En cada push, GitHub Actions las corre en Linux,
macOS y Windows. Los tests con
archivos de audio reales solo corren si defines `DISKTUI_TEST_MEDIA`; sin ella se saltan.

## Hecho con vibe coding

DiskTUI es un proyecto **vibecoded**: nació y creció conversando con
[Claude](https://claude.ai), el asistente de Anthropic. La idea, las decisiones, qué
probar y qué cambiar vinieron de [@benyens](https://github.com/benyens); el código lo
escribió Claude a partir de esa conversación, una idea a la vez: la flor primero, después
Spotify, el sistema solar, el ánimo, el herbario y el resto de las escenas.

Lo que eso implica, para quien lo lea:

- El código no se escribió a mano línea por línea. Está revisado con tests, `clippy` y
  probándolo, pero puede tener rincones raros.
- Cada parte se verificó como se pudo: tests automáticos, capturas de cada escena y uso
  real en un Mac. El [estado](#estado) dice qué está probado de verdad y qué no.
- Si encuentras algo que no funciona, abre un issue.

## Estado

- **Probado en macOS con Ghostty:** demo, render, menú, modo Spotify (captura solo de la
  app, carátula, cambio de canción), escenas jardín, sistema solar, océano y ciudad.
- **Escrito y probado solo con tests y capturas, todavía sin uso real en macOS:** escena
  automática, panel de detalles, fogata, tren, fondo del mar, fuegos artificiales, ánimo por
  sección, transiciones, momento del drop, póster, GIF vertical, flechas y pantalla de
  espera.
- **Pulso, tonalidad y ánimo:** probados con audio sintético de tempo y acordes conocidos
  (tempo dentro de ±2 BPM, golpes a menos de 60 ms). Con música real pueden fallar, sobre
  todo el ánimo; para eso están `--animo` y las correcciones de la tecla `d`.
- **Apple Music y la fórmula de Homebrew:** escritos sin poder ejecutarlos. Experimentales.
- **Windows:** demo, modo archivo y modo Spotify. Compila y pasa las pruebas en Windows
  (GitHub Actions), pero no se ha usado de verdad en un PC con Windows. Experimental.
- **Cartelera, filtros, minijuego y las escenas nuevas:** probados con tests y capturas en
  una terminal simulada, todavía sin uso real.
- **Espectro, ASCII/Matrix, atajos, calibración, fondo 4K y wrapped:** igual, con tests y
  capturas.
- **Videos MP4:** probados con ffmpeg 6 en Linux (imagen, sonido, 1080×1920). El audio
  desde Spotify todavía no se ha probado en un Mac. La katakana de Matrix depende de que la fuente de la terminal la tenga (casi
  todas la toman de otra fuente del sistema).

## Ideas

- Más escenas: bosque nevado.
- Listas de reproducción en modo archivo.

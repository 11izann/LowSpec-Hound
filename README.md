<div align="center">

# LowSpec-Hound

**Juega en un PC de 8 GB de VRAM y 16 GB de RAM.**
Una distribución de [foxhound](https://github.com/readmet3xt-lab/foxhound) preparada, probada y simplificada para PCs modestos.

[![Release](https://img.shields.io/github/v/release/11izann/LowSpec-Hound?include_prereleases&label=release&color=orange)](https://github.com/11izann/LowSpec-Hound/releases)
[![Windows](https://img.shields.io/badge/Windows-10%20%7C%2011-0078D6?logo=windows)](#requisitos)
[![VRAM](https://img.shields.io/badge/VRAM-8%20GB-76B900?logo=nvidia)](#requisitos)
[![RAM](https://img.shields.io/badge/RAM-16%20GB-blue)](#requisitos)
[![License](https://img.shields.io/badge/license-GPL--3.0-green)](LICENSE)
[![Estado](https://img.shields.io/badge/estado-en%20desarrollo-yellow)](#fallos-conocidos)

**[⬇️ Descargar](https://github.com/11izann/LowSpec-Hound/releases/latest)** ·
**[Instalación en 3 pasos](#instalación-en-3-pasos)** ·
**[Problemas](docs/troubleshooting.md)** ·
**[Cuestionario de prueba](https://github.com/11izann/LowSpec-Hound/issues/new?template=feedback.yml)** ·
**[English](#english)**

</div>

> [!IMPORTANT]
> **Este repositorio no contiene archivos, código ni recursos del juego.** Necesitas tu propia copia, obtenida
> legalmente. LowSpec-Hound no está afiliado ni respaldado por el desarrollador o el editor del título,
> Microsoft/Xbox, NVIDIA ni AMD. Las descargas oficiales solo están en
> [Releases](https://github.com/11izann/LowSpec-Hound/releases).

---

## Índice

- [Novedades de v0.8.2-lowspec.2](#novedades-de-v082-lowspec2)
- [Qué es](#qué-es)
- [Resultados](#resultados)
- [Requisitos](#requisitos)
- [Instalación en 3 pasos](#instalación-en-3-pasos)
- [Ajustes del lanzador](#ajustes-del-lanzador)
- [Panel de estadísticas (F3)](#panel-de-estadísticas-f3)
- [Fallos conocidos](#fallos-conocidos)
- [Reportar un problema](#reportar-un-problema)
- [Hoja de ruta](#hoja-de-ruta)
- [Compilar desde el código](#compilar-desde-el-código)
- [Créditos](#créditos)
- [Licencia](#licencia)
- [English](#english)

---

## Novedades de v0.8.2-lowspec.2

| | Novedad |
|---|---|
| 📊 | **Panel de estadísticas (F3)**: FPS, procesador, RAM, VRAM y gráficas de los dos últimos minutos, dentro del juego. [Más abajo](#panel-de-estadísticas-f3). |
| ⚡ | **+12 % de FPS** en el mundo abierto con 6 núcleos (11,6 → 13,0), con menos trabajo de procesador por fotograma. |
| 🔊 | **Audio con bastantes menos cortes**: el decodificador de audio tiene prioridad sobre los hilos de ayuda. |
| 💡 | Interiores bien iluminados: se omiten solo pasadas de trazado de rayos que no se notan. |

Antes, en v0.8.2-lowspec.1:

- instalación en 3 pasos con un lanzador que se configura solo;
- texturas en calidad reducida;
- el doble de tiempo para subir texturas;
- distancia reducida automática;
- foxhound v0.8.2.

Detalles en el [registro de cambios](CHANGELOG.md).

## Qué es

[foxhound](https://github.com/readmet3xt-lab/foxhound), basado en [VIctory](https://github.com/Marvisak/VIctory),
es una capa de compatibilidad que ejecuta un título de Xbox Series en Windows, de forma nativa, a partir de los
archivos que **tú** aportas. Está pensado y probado en PCs con 12 GB de VRAM o más y 32 GB de RAM.

En un PC con **8 GB de VRAM y 16 GB de RAM** el juego se cerraba siempre en las mismas zonas:

- se llenaban la memoria de la gráfica y la parte de la RAM que Windows le presta;
- las subidas de datos fallaban (`0x8007000E`);
- Windows reiniciaba la gráfica (*device removed*).

**LowSpec-Hound** reúne lo que lo resolvió, dentro de un lanzador que lo hace todo solo:

| | Qué hace | Efecto |
|---|---|---|
| 🎯 | **Distancia de detalle reducida** en los ajustes del propio juego | El juego carga menos mundo a lo lejos. **Es lo que acabó con los cierres.** |
| 🖼️ | **Texturas en calidad reducida** | Menos VRAM, y las texturas llegan a tiempo |
| ⚙️ | **Ajustes probados para 8 GB / 16 GB**, puestos por defecto | Perfil Series S, DLSS Balanced, AMD FSR 3 ×2 |
| 🧩 | **Configuración automática** | Descarga lo necesario de NVIDIA y AMD, prepara la caché y ajusta Windows |

## Resultados

PC de prueba: **NVIDIA RTX 3070 8 GB** · **Intel Core i5-10400F** · **16 GB DDR4** · Windows 11 ·
archivo de paginación de 32 GB. Versión del título: Xbox Series v1.0.2.1.

| | foxhound sin ajustes | v0.8.1-lowspec.1 | **v0.8.2-lowspec.1** |
|---|---|---|---|
| Fallos de memoria | 18.000–59.000 en los 30 s antes de cada cierre | 0 en una hora | **0** |
| Cierres | Siempre antes del mundo abierto | Ninguno | **Ninguno** |
| Texturas pendientes en mundo abierto | — | Hasta 14.000, algunas durante **minutos** | Se ponen al día en **segundos** |
| FPS reales en mundo abierto | — (se cerraba) | 9–15 | **10–23** (×2 en pantalla con FSR 3) |
| Imagen | — | Zonas negras, ruido de colores, árboles azules | **Mucho mejor**, con algún parpadeo suelto |

**v0.8.2-lowspec.2** frente a v0.8.2-lowspec.1. Las dos se probaron con los mismos ajustes, los de
[la captura](#ajustes-con-los-que-se-probó), en el mundo abierto:

| | v0.8.2-lowspec.1 | **v0.8.2-lowspec.2** |
|---|---|---|
| FPS reales (media) | 11,6 | **13,0** (+12 %) |
| Procesador por fotograma | 63 ms | **58 ms** |
| Copias de memoria por fotograma | 31 ms | **28 ms** |
| Cortes de audio | Frecuentes | **Bastantes menos** |
| Tirones largos (más de 0,3 s) | En el 4,6 % de los segundos | En el 5,0 % (igual) |
| Fallos de memoria / cierres | 0 / ninguno | **0 / ninguno** |

## Requisitos

| | Mínimo (probado) | Recomendado |
|---|---|---|
| Sistema | Windows 10/11 64 bits | Windows 11 |
| Procesador | 6 núcleos con AVX2 (i5-10400F) | 8 núcleos o más |
| Gráfica | NVIDIA RTX de 8 GB (RTX 3070) | NVIDIA RTX de 12 GB o más |
| RAM | **16 GB** | 32 GB |
| Archivo de paginación | **32 GB** en un SSD | 32 GB en un SSD |
| Disco | SSD, ~10 GB libres para cachés | NVMe |
| Internet | Solo el primer arranque, para descargar DLSS y FSR 3 | |

Y **tu propia copia del título**: la carpeta con su `.exe`.

> [!TIP]
> Con **32 GB de RAM** el margen es mucho mayor. Si tu placa tiene ranuras libres, añadir 2×8 GB de DDR4 es la
> mejora más barata y la que más se nota.

## Instalación en 3 pasos

### Antes de nada: archivo de paginación de 32 GB

Imprescindible con 16 GB de RAM. Se hace una sola vez:

1. Inicio → escribe **Ver la configuración avanzada del sistema** → ábrelo.
2. *Rendimiento* → **Configuración** → pestaña **Opciones avanzadas** → *Memoria virtual*: **Cambiar**.
3. Quita **Administrar automáticamente el tamaño del archivo de paginación**.
4. Elige tu SSD → **Tamaño personalizado** → inicial **32768** y máximo **32768** → **Establecer** → **Aceptar**.
5. Reinicia el PC.

### 1. Descargar

Descarga **`LowSpec-Hound-windows-x64.zip`** de la [última versión](https://github.com/11izann/LowSpec-Hound/releases/latest)
y descomprímelo donde quieras, por ejemplo en `Descargas`. Se crea la carpeta `LowSpec-Hound`.

### 2. Abrir y elegir el juego

1. Abre **`LowSpec-Hound.exe`**. Si Windows avisa de "editor desconocido": *Más información* → **Ejecutar de todas formas**.
   El aviso sale porque los programas no están firmados; puedes compilarlos tú mismo desde el código.
2. Elige la **carpeta de tu copia del juego**.
3. Responde **Sí** a las preguntas del primer arranque:

   | Pregunta | Qué hace |
   |---|---|
   | ¿Descargar DLSS? | Descarga los archivos de NVIDIA (unos 70 MB) de su GitHub oficial y comprueba su firma. No pueden venir en el zip por su licencia. |
   | ¿Descargar FSR 3? | Descarga los archivos de AMD (unos 30 MB) de su GitHub oficial y comprueba que son los probados. |
   | ¿Dar más margen a la gráfica? | Sube el tiempo que Windows espera antes de reiniciar la gráfica. Pide permiso de administrador. **Reinicia el PC después.** |

El lanzador ya viene con los [ajustes recomendados](#ajustes-del-lanzador). No hace falta tocar nada.

### 3. Jugar

1. Pulsa **Play**.
2. **La primera vez** tarda más:
   - Traduce los shaders, unos minutos.
   - Después aparece *Compiling pipelines* con muchas horas estimadas, porque intenta preparar los más de 80.000 del
     juego. **Espera a que pase de unos 3.000** y pulsa **Skip: compile while playing**. El resto se prepara mientras
     juegas: las zonas nuevas van a tirones la primera vez.
   - Lo ya preparado se guarda. Si algún día lo dejas terminar entero (2–3 horas), no vuelve a salir hasta la
     siguiente versión.
3. Las siguientes veces: abre `LowSpec-Hound.exe` y **Play**.

> [!NOTE]
> **Guardar:** el juego guarda solo al terminar misiones y al cambiar de capítulo; en mitad de una misión no se puede
> guardar. Si se cierra, vuelves al último guardado.

## Ajustes del lanzador

Vienen así por defecto en LowSpec-Hound:

| Opción | Valor | Por qué |
|---|---|---|
| Resolution | **1080p class: Series S profile** | El perfil más ligero en memoria de gráfica |
| DLSS | **Balanced** | Buena imagen sin cargar la gráfica |
| Frame Generation | **AMD FSR 3, 2x** (RTX 20/30) | El doble de fotogramas en pantalla. En RTX 40/50 puedes elegir la de NVIDIA. |
| Texture loading | **Auto (all detail)** | *Detail on demand* llena antes la VRAM con 8 GB |
| **Texture quality** | **Reduced** | Texturas grandes a la mitad de tamaño: menos VRAM, llegan antes. *Full* las deja como el juego. |
| **Draw distance** | **Reduced** | `lodScale` 0.6, `grassLod` 0.3, `smallCullThreshold` 2.0 en los ajustes del propio juego. Guarda el original. *The game's own* lo devuelve. |
| Dark areas | As tested (0.8) | Súbelo a 1.0 si lo ves muy oscuro; no afecta al rendimiento |
| Frame rate | **30 fps** | El ritmo del título |
| Log | **Full** | Para poder diagnosticar si algo falla |
| Stats panel (F3) | **On** | Muestra el [panel de estadísticas](#panel-de-estadísticas-f3) dentro del juego |

> [!TIP]
> Con **32 GB de RAM o una gráfica de 12 GB o más**, prueba *Texture quality: Full* y *Draw distance: The game's own*
> para ver el juego con todo su detalle.

### Ajustes con los que se probó

Así fue la prueba de v0.8.2-lowspec.2 en la RTX 3070 8 GB / 16 GB, y fue bien:

<p align="center"><img src="docs/images/ajustes-probados.png" alt="Ajustes del lanzador con los que se probó v0.8.2-lowspec.2" width="520"></p>

Lo único distinto de los ajustes por defecto es **Texture quality: Full**.

- Con una gráfica de 8 GB fue bien: la VRAM se quedó en 6,1–6,6 GB de 7.
- Si ves **zonas negras, de colores o texturas que no cargan**, vuelve a **Reduced**.

`tools\distancia` contiene la versión manual de la distancia reducida (`APLICAR-DISTANCIA.bat` /
`RESTAURAR-DISTANCIA.bat`), por si usas otro lanzador.

## Panel de estadísticas (F3)

Es una caja arriba a la izquierda del juego. **F3** la muestra y la oculta mientras juegas.

| Línea | Qué indica |
|---|---|
| FPS / FRAME / LONGEST | Fotogramas por segundo reales, lo que dura cada uno y el más largo |
| Segunda y tercera línea | Los ajustes en uso: consola, DLSS, generación de fotogramas y calidad de texturas |
| DRAWS / DROPPED | Dibujos por fotograma y los que se pierden. Si *DROPPED* es alto, faltan objetos o salen coches verdes. |
| SUBMIT BUSY / WAITS FOR GPU | El tiempo del procesador preparando cada fotograma, y lo que espera a la gráfica |
| GPU BUSY / IDLE BEHIND US | El tiempo de la gráfica, y lo que espera al procesador |
| CPU GAME / PC | Uso de procesador del juego y del PC entero. Cerca del 100 %: el procesador es el límite. |
| RAM / FREE RAM / COMMIT LEFT | RAM del juego, RAM libre y memoria virtual que queda. Con poca *COMMIT LEFT* puede cerrarse. |
| VRAM / SHARED | Memoria de la gráfica y la RAM que Windows le presta |
| Gráficas | Los dos últimos minutos de FPS, procesador, RAM y VRAM |

> [!TIP]
> Si algo va mal, **una captura con el panel a la vista** es lo más útil para reportarlo.

## Fallos conocidos

| Fallo | Por qué pasa | Estado |
|---|---|---|
| **Tirones**, y a veces sensación de **cámara lenta** | La capa gasta mucho procesador traduciendo la memoria de la consola; con 6 núcleos va al límite (70–90 %) | Algo mejor en v0.8.2-lowspec.2 (+12 % FPS) |
| **Microcortes de audio** | Mismo motivo: cuando el procesador va al límite, el audio llega tarde | **Bastantes menos** en v0.8.2-lowspec.2 |
| **Puntos blancos brillantes** en suelos a la sombra de algunos interiores, como la casa de Jason | Rayos de sombra que no encuentran su geometría | Hay un arreglo en VIctory-NVIDIA; por portar |
| **Coches verdes o grises** y objetos que faltan en algunos interiores | Dibujos que se pierden porque su pipeline aún no existe (foxhound #103). Se ve en *DROPPED*. | Hay un arreglo en otros forks; por portar |
| **Calidad de imagen media-baja** | Texturas reducidas, perfil Series S y distancia reducida: es el precio de que quepa en 8 GB / 16 GB | Con más memoria, usa *Full* |
| **Algún parpadeo de texturas** en zonas nuevas | Texturas que aún están llegando | Mucho menos que en v0.8.1-lowspec.1 |
| **Primera vez en cada escena**: lenta y con objetos que faltan | Compila sus pipelines | Solo la primera vez |

Más soluciones en **[docs/troubleshooting.md](docs/troubleshooting.md)**.

## Reportar un problema

> [!TIP]
> **¿Has probado una versión?** Rellena el **[cuestionario de prueba](https://github.com/11izann/LowSpec-Hound/issues/new?template=feedback.yml)**:
> preguntas tipo test, unos 3 minutos, con capturas y log adjuntos. Así se decide qué se queda en la siguiente versión.

Para un fallo concreto, abre un [issue](https://github.com/11izann/LowSpec-Hound/issues/new/choose) y adjunta:

1. **El log de la partida**: el `lowspec-hound-<fecha>-<hora>.log` más reciente de
   `%LOCALAPPDATA%\LowSpec-Hound\logs\`. El botón **Logs** del lanzador abre esa carpeta.
2. **El registro de cierres**, si lo hay: `%LOCALAPPDATA%\victory\data\7952987A\crashes.log`.
3. Una **captura con el [panel F3](#panel-de-estadísticas-f3)** a la vista.
4. Tu **gráfica, RAM, procesador, Windows**, y dónde estabas en el juego.

Sin el log solo podemos adivinar.

## Hoja de ruta

- [x] Distancia de detalle reducida: sin cierres por memoria con 16 GB.
- [x] Guía en español y ajustes probados.
- [x] foxhound **v0.8.2**.
- [x] Más tiempo por fotograma para subir texturas.
- [x] Texturas en calidad reducida.
- [x] Lanzador que se configura solo: instalación en 3 pasos.
- [x] Panel de estadísticas (F3) en el juego.
- [x] Menos carga de procesador y menos cortes de audio en procesadores de 6 núcleos.
- [ ] Coches verdes y objetos que faltan: pipelines precompilados.
- [ ] Puntos blancos en sombras de interiores.
- [ ] Menos tirones.
- [ ] Compilación automática de las versiones en GitHub Actions.

## Compilar desde el código

Instala las herramientas una vez:

```powershell
winget install Git.Git
```

```powershell
winget install Rustlang.Rustup
```

```powershell
winget install Microsoft.VisualStudio.2022.BuildTools --override "--add Microsoft.VisualStudio.Workload.VCTools --includeRecommended --passive"
```

Abre una ventana nueva de PowerShell, para que encuentre `git` y `cargo`:

```powershell
git clone https://github.com/11izann/LowSpec-Hound
```

```powershell
cd LowSpec-Hound
```

```powershell
.\scripts\build-launcher.ps1 -Package
```

- Tarda 10–15 minutos la primera vez.
- La versión de Rust de `rust-toolchain.toml` se instala sola.
- El resultado queda en `target\LowSpec-Hound` y `target\LowSpec-Hound-windows-x64.zip`.

## Créditos

Todo el trabajo de la capa de compatibilidad es de sus autores:

- **[foxhound](https://github.com/readmet3xt-lab/foxhound)**, de readmet3xt-lab y sus colaboradores.
- **[VIctory](https://github.com/Marvisak/VIctory)** y todos los proyectos y colaboradores que nombra la guía original.
- **[VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA)**: los scripts que descargan DLSS y FSR 3 de las
  webs oficiales (`tools\descargas`).

La guía original, con todos sus créditos, está en [docs/README-foxhound.md](docs/README-foxhound.md). El historial de
este repositorio conserva cada commit con su autor.

LowSpec-Hound añade:

- el modo de texturas reducidas;
- el lanzador que se configura solo y aplica la distancia reducida;
- los ajustes probados para 8 GB / 16 GB;
- el panel de estadísticas en todas las versiones;
- la prioridad del decodificador de audio, idea de VIctory-NVIDIA;
- la documentación en español.

Los interruptores de procesador y la lista de pasadas omitidas vienen de
[victory-4gb](https://github.com/Dathinel/victory-4gb) y [VIctory-Lite](https://github.com/didgori-1121/VIctory-Lite).

## Licencia

**GPL-3.0-or-later**, la misma que foxhound y VIctory: ver [LICENSE](LICENSE). Puedes usar, estudiar, modificar y
redistribuir este programa, siempre con su código fuente y bajo la misma licencia.

NVIDIA Streamline (DLSS) y AMD FidelityFX (FSR 3) pertenecen a sus dueños. No se incluyen: el lanzador los descarga
de sus webs oficiales cuando tú lo aceptas.

---

## English

**LowSpec-Hound** is a distribution of [foxhound](https://github.com/readmet3xt-lab/foxhound), itself based on
[VIctory](https://github.com/Marvisak/VIctory), set up and tested for **8 GB VRAM / 16 GB RAM** PCs.

- **No game files are included.** You need your own legally obtained copy of the title.
- **Not affiliated** with the title's developer or publisher, Microsoft/Xbox, NVIDIA or AMD.
- **Tested on:** RTX 3070 8 GB + i5-10400F + 16 GB of RAM. No out-of-memory failures, from the start into the open
  world. Textures catch up within seconds instead of minutes; 10-23 real fps in the open world, doubled on screen
  with FSR 3.

New in **v0.8.2-lowspec.2**:

- **Stats panel (F3)** in every build. It shows fps, CPU and GPU time, CPU use, RAM, free RAM, commit, VRAM and
  two minutes of graphs. F3 shows and hides it.
- **+12 % fps** in the open world on a 6-core CPU (11.6 to 13.0).
  - `FILL_TITLE`, `PLACED_READS`, `CARD_AWAKE=0` and `HELPER_PRIORITY=0` are on.
  - 41 character ray-tracing passes are left out.
- **Fewer audio cuts:** the audio decoder thread runs above the helper threads.
- Tested settings: [screenshot](docs/images/ajustes-probados.png), with *Texture quality: Full*.

From **v0.8.2-lowspec.1**:

- **Based on foxhound v0.8.2.**
- **3-step setup.** The `LowSpec-Hound.exe` launcher sets itself up:
  - it fetches DLSS and FSR 3 from NVIDIA's and AMD's own GitHub;
  - it makes its cache folder;
  - it raises Windows' GPU timeout, after asking;
  - it comes with the tested settings.
- **Reduced texture quality:** big textures are loaded at half size (`VICTORY_TEXTURE_SKIP_LEVELS`).
- **Reduced draw distance:** applied to the game's own `settings.xml` before each start, with a backup.
- **More time for textures:** 16 ms a frame for texture uploads.

Setup:

1. Set a 32 GB page file and reboot.
2. Unzip the release.
3. Open `LowSpec-Hound.exe`, choose your game folder and answer Yes to the first-start questions.
4. Press Play.

Known issues on a 6-core CPU:

- stutter, sometimes a slow-motion feel;
- some audio micro-cuts, far fewer than before;
- white sparkles on shaded floors in some interiors;
- green or gray cars and missing objects in some interiors (dropped draws);
- medium-low picture quality;
- occasional texture flicker in new areas.

Licence: GPL-3.0-or-later. All credit for the layer goes to foxhound, VIctory, VIctory-NVIDIA and their contributors.

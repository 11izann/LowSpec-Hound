<div align="center">

# LowSpec-Hound

**Juega en un PC de 8 GB de VRAM y 16 GB de RAM.**
Una distribución de [foxhound](https://github.com/readmet3xt-lab/foxhound) preparada y probada para PCs modestos.

[![Release](https://img.shields.io/github/v/release/11izann/LowSpec-Hound?include_prereleases&label=release&color=orange)](https://github.com/11izann/LowSpec-Hound/releases)
[![Windows](https://img.shields.io/badge/Windows-10%20%7C%2011-0078D6?logo=windows)](#requisitos)
[![VRAM](https://img.shields.io/badge/VRAM-8%20GB-76B900?logo=nvidia)](#requisitos)
[![RAM](https://img.shields.io/badge/RAM-16%20GB-blue)](#requisitos)
[![License](https://img.shields.io/badge/license-GPL--3.0-green)](LICENSE)
[![Estado](https://img.shields.io/badge/estado-en%20desarrollo-yellow)](#fallos-conocidos)

**[Descargar](https://github.com/11izann/LowSpec-Hound/releases/latest)** ·
**[Instalación](#instalación-paso-a-paso)** ·
**[Problemas](docs/troubleshooting.md)** ·
**[English](#english)**

</div>

> [!IMPORTANT]
> **Este repositorio no contiene archivos, código ni recursos del juego.** Necesitas tu propia copia, obtenida
> legalmente. LowSpec-Hound no está afiliado ni respaldado por el desarrollador o el editor del título,
> Microsoft/Xbox, NVIDIA ni AMD. Las descargas oficiales solo están en
> [Releases](https://github.com/11izann/LowSpec-Hound/releases).

---

## Índice

- [Qué es](#qué-es)
- [Resultados](#resultados)
- [Requisitos](#requisitos)
- [Instalación paso a paso](#instalación-paso-a-paso)
- [Ajustes recomendados](#ajustes-recomendados)
- [Herramientas incluidas](#herramientas-incluidas)
- [Cada vez que juegues](#cada-vez-que-juegues)
- [Fallos conocidos](#fallos-conocidos)
- [Reportar un problema](#reportar-un-problema)
- [Hoja de ruta](#hoja-de-ruta)
- [Compilar desde el código](#compilar-desde-el-código)
- [Créditos](#créditos)
- [Licencia](#licencia)
- [English](#english)

---

## Qué es

[foxhound](https://github.com/readmet3xt-lab/foxhound), basado en [VIctory](https://github.com/Marvisak/VIctory),
es una capa de compatibilidad que ejecuta un título de Xbox Series en Windows, de forma nativa, a partir de los
archivos que **tú** aportas. Está pensado y probado en PCs con 12 GB de VRAM o más y 32 GB de RAM.

En un PC con **8 GB de VRAM y 16 GB de RAM** el juego se cerraba siempre en las mismas zonas: se llenaban la memoria
de la gráfica y la parte de la RAM que Windows le presta, las subidas de datos fallaban (`0x8007000E`) y Windows
reiniciaba la gráfica (*device removed*).

**LowSpec-Hound** reúne lo que lo resolvió:

| | Qué hace | Efecto |
|---|---|---|
| 🎯 | **Distancia de detalle reducida** en los ajustes del propio juego | El juego carga menos mundo a lo lejos. **Es lo que acabó con los cierres.** |
| ⚙️ | **Ajustes del lanzador probados** para 8 GB / 16 GB | Perfil Series S, DLSS Balanced, AMD FSR 3 ×2 |
| 📖 | **Guía completa en español** | Instalación, preparación de Windows, solución de problemas |

> [!NOTE]
> En esta versión el código de la capa es el de foxhound sin cambios (commit `39e33eb0`, entre v0.8.1 y v0.8.2).
> Las mejoras de código para PCs de poca memoria están en la [hoja de ruta](#hoja-de-ruta).

## Resultados

PC de prueba: **NVIDIA RTX 3070 8 GB** · **Intel Core i5-10400F** · **16 GB DDR4** · Windows 11 ·
archivo de paginación de 32 GB. Versión del título: Xbox Series v1.0.2.1.

Sesión de **una hora seguida** (2026-11-30): desde el principio, pasando la primera gran misión y la huida, hasta el
mundo abierto y la primera partida guardada.

| | foxhound sin ajustes | **LowSpec-Hound** |
|---|---|---|
| Fallos de memoria (subidas fallidas) | 18.000–59.000 en los 30 s antes de cada cierre | **0 en una hora** |
| Cierres | Siempre antes del mundo abierto | **Ninguno** |
| FPS reales en interiores | 15–23 | **20–30** |
| FPS reales en mundo abierto | — (se cerraba) | **9–15** (×2 en pantalla con FSR 3) |

## Requisitos

| | Mínimo (probado) | Recomendado |
|---|---|---|
| Sistema | Windows 10/11 64 bits | Windows 11 |
| Procesador | 6 núcleos con AVX2 (i5-10400F) | 8 núcleos o más |
| Gráfica | NVIDIA RTX de 8 GB (RTX 3070) | NVIDIA RTX de 12 GB o más |
| RAM | **16 GB** | 32 GB |
| Archivo de paginación | **32 GB** en un SSD | 32 GB en un SSD |
| Disco | SSD, ~10 GB libres para cachés | NVMe |

Además necesitas:

- **Tu propia copia del título**: la carpeta con su `.exe`.
- **NVIDIA Streamline** para DLSS. Su licencia no permite incluirlo aquí: mira el [paso 3](#3-dlss-y-fsr-3).
- **AMD FidelityFX** para la generación de fotogramas FSR 3: también en el [paso 3](#3-dlss-y-fsr-3).

> [!TIP]
> Con **32 GB de RAM** el margen es mucho mayor. Si tu placa tiene ranuras libres, añadir 2×8 GB de DDR4 es la
> mejora más barata y la que más se nota.

## Instalación paso a paso

### 1. Preparar Windows

Se hace una sola vez.

**Archivo de paginación de 32 GB** (imprescindible con 16 GB de RAM):

1. Inicio → escribe **Ver la configuración avanzada del sistema** → ábrelo.
2. *Rendimiento* → **Configuración** → pestaña **Opciones avanzadas** → *Memoria virtual*: **Cambiar**.
3. Quita **Administrar automáticamente el tamaño del archivo de paginación**.
4. Elige tu SSD → **Tamaño personalizado** → inicial **32768** y máximo **32768** → **Establecer** → **Aceptar**.
5. Reinicia el PC.

**Más margen antes de que Windows reinicie la gráfica** (recomendado). Abre PowerShell **como administrador** y
ejecuta:

```powershell
reg add "HKLM\SYSTEM\CurrentControlSet\Control\GraphicsDrivers" /v TdrDelay /t REG_DWORD /d 10 /f
```

```powershell
reg add "HKLM\SYSTEM\CurrentControlSet\Control\GraphicsDrivers" /v TdrDdiDelay /t REG_DWORD /d 20 /f
```

Reinicia el PC.

### 2. Descargar

1. Descarga **`LowSpec-Hound-windows-x64.zip`** de la [última versión](https://github.com/11izann/LowSpec-Hound/releases/latest).
2. Descomprímelo donde quieras, por ejemplo en `Descargas\LowSpec-Hound`.

Contenido:

```
LowSpec-Hound\
├─ Foxhound.exe          el lanzador
├─ victory.exe           la capa
├─ LEEME.txt             guía rápida
├─ README.txt            guía del lanzador (inglés)
├─ LICENSE               GPL-3.0
└─ tools\
   └─ distancia\         APLICAR-DISTANCIA.bat, RESTAURAR-DISTANCIA.bat
```

### 3. DLSS y FSR 3

**NVIDIA Streamline (DLSS)**

1. Consigue el SDK de NVIDIA Streamline. Los pasos están en la [guía de foxhound](docs/README-foxhound.md#set-up).
2. Copia su carpeta `bin\x64` dentro de la de LowSpec-Hound, con el nombre `Streamline`.

Sin Streamline también funciona, pero sin DLSS.

**AMD FSR 3 (generación de fotogramas en RTX 20/30)**

1. Crea una carpeta **`fidelityfx`** junto a `victory.exe`.
2. Descarga el [AMD FidelityFX SDK](https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/releases)
   (licencia MIT).
3. De su carpeta `signedbin`, copia a `fidelityfx` estos dos archivos:
   `amd_fidelityfx_loader_dx12.dll` y `amd_fidelityfx_framegeneration_dx12.dll`.

| Tu gráfica | Generación de fotogramas |
|---|---|
| RTX 40 / RTX 50 | DLSS Frame Generation, o FSR 3 |
| RTX 20 / RTX 30 | **AMD FSR 3** (la de NVIDIA no está disponible) |

### 4. Primer arranque

1. Abre **`Foxhound.exe`**. Si Windows avisa de "editor desconocido": *Más información* → **Ejecutar de todas formas**.
   El aviso sale porque los programas no están firmados; puedes compilarlos tú mismo desde el código.
2. **Game folder**: la carpeta de tu copia del título.
3. **Streamline folder**: la carpeta `Streamline` del paso 3.
4. **Cache folder**: crea una carpeta `cache` dentro de la de LowSpec-Hound y elígela.
5. Pon los [ajustes recomendados](#ajustes-recomendados).
6. Pulsa **Play**.
7. La primera vez traduce los shaders, unos minutos. Después aparece *Compiling pipelines* con muchas horas
   estimadas, porque los compila todos:
   - **Skip**: juegas ya. Cada escena nueva irá lenta la primera vez mientras compila los suyos.
   - **Dejarlo terminar** una vez: después nunca más.
8. Llega al **menú principal del juego** y cierra. Así el juego crea su archivo de ajustes.

### 5. Bajar la distancia de detalle

> [!IMPORTANT]
> Este es el paso que evita los cierres por memoria.

Ejecuta **`tools\distancia\APLICAR-DISTANCIA.bat`**. Cambia tres valores del archivo de ajustes del propio juego
(`settings.xml`) y guarda una copia del original:

| Ajuste | Original | LowSpec-Hound | Efecto |
|---|---|---|---|
| `lodScale` | 1.0 | **0.6** | Distancia a la que el mundo se ve con detalle |
| `grassLod` | 0.8 | **0.3** | Distancia y cantidad de hierba |
| `smallCullThreshold` | 1.0 | **2.0** | Los objetos pequeños lejanos dejan de dibujarse antes |

- Para dejarlo como estaba: **`tools\distancia\RESTAURAR-DISTANCIA.bat`**.
- **No cambies los gráficos en el menú del juego**: podría reescribir el archivo y quitar estos valores.

## Ajustes recomendados

En `Foxhound.exe`, para 8 GB de VRAM y 16 GB de RAM:

| Opción | Valor | Por qué |
|---|---|---|
| Resolution | **1080p class: Series S profile** | El perfil más ligero en memoria de gráfica |
| DLSS | **Balanced** | Buena imagen sin cargar la gráfica (con DLSS Quality y FSR 3, foxhound avisa de congelaciones) |
| Frame Generation | **AMD FSR 3, 2x** | El doble de fotogramas en pantalla en RTX 20/30 |
| Display | Fullscreen | |
| VRAM limit | Auto | |
| Texture loading | **Auto (all detail)** | *Detail on demand* llenó antes la VRAM en nuestras pruebas |
| Water | With its light | |
| Frame rate | **30 fps** | El ritmo del título; más no se alcanza en mundo abierto |
| Log | **Full** | Para poder diagnosticar si algo falla |

## Herramientas incluidas

### `tools\distancia`

| Archivo | Qué hace |
|---|---|
| `APLICAR-DISTANCIA.bat` | Aplica la distancia reducida. Guarda `settings.xml.original` la primera vez. Sirve para todos los perfiles. |
| `RESTAURAR-DISTANCIA.bat` | Vuelve a poner el `settings.xml` original. |

## Cada vez que juegues

Abre **`Foxhound.exe`** → **Play**. La distancia reducida se queda aplicada; no hace falta repetir el paso 5.

> [!NOTE]
> **Guardar:** el juego guarda solo al terminar misiones y al cambiar de capítulo; en mitad de una misión no se puede
> guardar. Si se cierra, vuelves al último guardado.

## Fallos conocidos

| Fallo | Por qué pasa | Estado |
|---|---|---|
| **Texturas que tardan en mundo abierto**: zonas negras, "ruido de colores" en suelos y cristales, árboles azules | En zonas nuevas, la cola de texturas por subir a la gráfica llega a miles; la capa solo dedica 8 ms por fotograma a subirlas | En la [hoja de ruta](#hoja-de-ruta) |
| **9–15 FPS reales en mundo abierto** con un procesador de 6 núcleos | La capa gasta mucho procesador traduciendo la memoria de la consola | Mejora con cada versión de foxhound |
| **Primera vez en cada escena**: lenta y con objetos que faltan | Compila sus pipelines | Solo la primera vez |

Más soluciones en **[docs/troubleshooting.md](docs/troubleshooting.md)**.

## Reportar un problema

Abre un [issue](https://github.com/11izann/LowSpec-Hound/issues/new/choose) y adjunta:

1. **El log de la partida**, de `%LOCALAPPDATA%\foxhound\logs\`: el `foxhound-<fecha>-<hora>.log` más reciente.
   Pega `%LOCALAPPDATA%` en la barra de direcciones del Explorador para llegar.
2. **El registro de cierres**, si lo hay: `%LOCALAPPDATA%\victory\data\7952987A\crashes.log`.
3. Tu **gráfica, RAM, procesador, Windows**, y dónde estabas en el juego.

Sin el log solo podemos adivinar.

## Hoja de ruta

- [x] Distancia de detalle reducida: sin cierres por memoria con 16 GB.
- [x] Guía en español y ajustes probados.
- [ ] Pasar a foxhound **v0.8.2**: mejoras de procesador, partículas, agua.
- [ ] **Más tiempo por fotograma para subir texturas**: menos texturas negras y de colores.
- [ ] Modo **texturas en calidad baja**: texturas más pequeñas, menos VRAM y que lleguen antes.
- [ ] Aplicar la distancia reducida **desde el propio lanzador**.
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
- El resultado queda en `target\foxhound-windows-x64`. Copia dentro la carpeta `tools` y ya está.

## Créditos

Todo el trabajo de la capa de compatibilidad es de sus autores:

- **[foxhound](https://github.com/readmet3xt-lab/foxhound)**, de readmet3xt-lab y sus colaboradores.
- **[VIctory](https://github.com/Marvisak/VIctory)** y todos los proyectos y colaboradores que nombra la guía original.

La guía original, con todos sus créditos, está en [docs/README-foxhound.md](docs/README-foxhound.md). El historial de
este repositorio conserva cada commit con su autor.

LowSpec-Hound añade:

- las herramientas de `tools`;
- los ajustes probados para 8 GB / 16 GB;
- la documentación en español.

## Licencia

**GPL-3.0-or-later**, la misma que foxhound y VIctory: ver [LICENSE](LICENSE). Puedes usar, estudiar, modificar y
redistribuir este programa, siempre con su código fuente y bajo la misma licencia.

NVIDIA Streamline y AMD FidelityFX pertenecen a sus dueños y no se incluyen.

---

## English

**LowSpec-Hound** is a distribution of [foxhound](https://github.com/readmet3xt-lab/foxhound), itself based on
[VIctory](https://github.com/Marvisak/VIctory), set up and tested for **8 GB VRAM / 16 GB RAM** PCs.

- **No game files are included.** You need your own legally obtained copy of the title.
- **Not affiliated** with the title's developer or publisher, Microsoft/Xbox, NVIDIA or AMD.
- **Result:** on an RTX 3070 8 GB + i5-10400F + 16 GB of RAM, a **one-hour session with zero out-of-memory
  failures**, from the start into the open world. Before, it always crashed before the open world.

What it adds to foxhound (layer code unchanged at `39e33eb0` in this release):

- **`tools/distancia`** lowers the title's own detail distance in its `settings.xml`, with a backup and a restore
  script: `lodScale` 0.6, `grassLod` 0.3, `smallCullThreshold` 2.0. This is what stopped the crashes.
- **Tested launcher settings:** Series S profile, DLSS Balanced, AMD FSR 3 2x frame generation, textures Auto.

Setup in short:

1. Set a 32 GB page file and reboot.
2. Unzip the release.
3. Set the launcher as in [Recommended settings](#ajustes-recomendados).
4. Start the title once, to its main menu.
5. Run `tools\distancia\APLICAR-DISTANCIA.bat`.

Known issues:

- Late textures in the open world: black, rainbow noise, blue trees.
- 9-15 real fps in the open world on a 6-core CPU.

Licence: GPL-3.0-or-later. All credit for the layer goes to foxhound, VIctory and their contributors.

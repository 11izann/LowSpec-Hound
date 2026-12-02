<div align="center">

# LowSpec-Hound

**Juega en un PC de 8 GB de VRAM y 16 GB de RAM.**
Una distribución de [foxhound](https://github.com/readmet3xt-lab/foxhound) preparada, probada y simplificada para PCs modestos.

[![Release](https://img.shields.io/github/v/release/11izann/LowSpec-Hound?include_prereleases&label=release&color=b455ff)](https://github.com/11izann/LowSpec-Hound/releases)
[![Windows](https://img.shields.io/badge/Windows-10%20%7C%2011-0078D6?logo=windows)](#requisitos)
[![VRAM](https://img.shields.io/badge/VRAM-8%20GB-76B900?logo=nvidia)](#requisitos)
[![RAM](https://img.shields.io/badge/RAM-16%20GB-blue)](#requisitos)
[![License](https://img.shields.io/badge/license-GPL--3.0-green)](LICENSE)
[![Estado](https://img.shields.io/badge/estado-en%20desarrollo-yellow)](#fallos-conocidos)

**[⬇️ Descargar](https://github.com/11izann/LowSpec-Hound/releases/latest)** ·
**[Instalar](#instalación)** ·
**[Actualizar](#si-ya-tenías-una-versión-anterior)** ·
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

- [Novedades de v0.8.2-lowspec.3](#novedades-de-v082-lowspec3)
- [El juego ya no va a cámara lenta: lo de los 8 FPS](#el-juego-ya-no-va-a-cámara-lenta-lo-de-los-8-fps)
- [Qué es](#qué-es)
- [Resultados](#resultados)
- [Requisitos](#requisitos)
- [Instalación](#instalación)
- [Si ya tenías una versión anterior](#si-ya-tenías-una-versión-anterior)
- [Modo para desarrolladores de Windows](#modo-para-desarrolladores-de-windows)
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

## Novedades de v0.8.2-lowspec.3

| | Novedad |
|---|---|
| 🐢➡️🐇 | **El juego va a velocidad real.** Por debajo de 15 FPS el mundo iba a cámara lenta; ahora va a su velocidad hasta los 8 FPS. [Explicado abajo](#el-juego-ya-no-va-a-cámara-lenta-lo-de-los-8-fps). |
| 🧊 | **La mitad de tirones largos** en gráficas NVIDIA, si activas el [modo para desarrolladores de Windows](#modo-para-desarrolladores-de-windows). |
| 🟣 | **Aspecto nuevo**: lanzador en lila con el logo en pixel art, y un **panel F3 rediseñado** con colores que avisan. |
| ⭐ | **Recommended settings** pone los ajustes probados con un clic. |
| 🧵 | **Menos hilos peleando con el juego** en procesadores de 6 núcleos. |
| 🧾 | **Logs que explican cada tirón**, para poder arreglarlos. |
| 📝 | **[Cuestionario de prueba](https://github.com/11izann/LowSpec-Hound/issues/new?template=feedback.yml)** para contar cómo te va. |

La lista completa de cambios, uno por uno, está en el [registro de cambios](CHANGELOG.md).

## El juego ya no va a cámara lenta: lo de los 8 FPS

**Lo que pasaba:** el juego, como en la consola, mueve su mundo **como mucho 1/15 de segundo por fotograma**
(66,7 ms). En una consola eso no se nota, porque va a 30 FPS: cada fotograma dura 33 ms y el mundo avanza esos 33 ms.

En un PC modesto el juego va a 10–12 FPS, y cada fotograma dura 85–100 ms. Pero el mundo **seguía avanzando solo
66,7 ms** por fotograma. El resto del tiempo se perdía, y todo (coches, gente, animaciones, el reloj del juego) iba
**más lento de lo normal**: la sensación de cámara lenta.

**Lo que hace esta versión:** sube ese máximo a **1/8 de segundo (125 ms)**. Así el mundo avanza lo que tiene que
avanzar **mientras el juego vaya a 8 FPS o más**.

| FPS reales | Cada fotograma dura | Velocidad del mundo antes | **Velocidad del mundo ahora** |
|---|---|---|---|
| 30 | 33 ms | 100 % | **100 %** |
| 15 | 67 ms | 100 % | **100 %** |
| 12 | 83 ms | 80 % | **100 %** |
| 10 | 100 ms | 67 % | **100 %** |
| **8** | **125 ms** | 53 % | **100 %** |
| 6 | 167 ms | 40 % | 75 % |

- **No sube los FPS**: el juego sigue haciendo los mismos fotogramas, pero el mundo va a su velocidad.
- Por debajo de 8 FPS vuelve a ir más lento, aunque menos que antes.
- Se elige en el lanzador, opción **Game speed**: *Real time down to 8 fps* (por defecto) o *The title's* para
  dejarlo como en la consola.
- A tan pocos FPS el juego mueve el mundo en pasos más grandes. Si notas algo raro en la física (coches que atraviesan
  cosas), cuéntalo en el [cuestionario](https://github.com/11izann/LowSpec-Hound/issues/new?template=feedback.yml)
  y prueba *The title's*.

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
| 🐇 | **Velocidad real** hasta 8 FPS | Sin cámara lenta en PCs modestos |
| ⚙️ | **Ajustes probados para 8 GB / 16 GB**, puestos por defecto | Perfil Series S, DLSS Balanced, AMD FSR 3 ×2 |
| 🧩 | **Configuración automática** | Descarga lo necesario de NVIDIA y AMD, prepara la caché y ajusta Windows |

## Resultados

PC de prueba: **NVIDIA RTX 3070 8 GB** · **Intel Core i5-10400F** (6 núcleos) · **16 GB DDR4** · Windows 11 ·
archivo de paginación de 32 GB. Versión del título: Xbox Series v1.0.2.1.

| | foxhound sin ajustes | v0.8.1-lowspec.1 | v0.8.2-lowspec.1 | v0.8.2-lowspec.2 | **v0.8.2-lowspec.3** |
|---|---|---|---|---|---|
| Cierres | Siempre antes del mundo abierto | Ninguno | Ninguno | Ninguno | **Ninguno** |
| FPS reales en mundo abierto | — (se cerraba) | 9–15 | 10–23 | 11–13 | **11–13** (×2 en pantalla con FSR 3) |
| Velocidad del mundo a 11–12 FPS | — | 60–75 % | 60–75 % | 60–75 % | **100 %** |
| Cortes de audio | — | Frecuentes | Frecuentes | Bastantes menos | **Bastantes menos** |

**Tirones largos con v0.8.2-lowspec.3**, mismo recorrido (Hamlet norte, una tienda y un tiroteo):

| | Sin el modo para desarrolladores | **Con el modo para desarrolladores** |
|---|---|---|
| Segundos con un parón de más de 0,3 s | 11,4 % | **4,6 %** |
| Parones de más de 0,3 s | 44 | **20** |
| FPS reales | 11,8 | 11,4 (igual) |

> [!NOTE]
> **De dónde salen los tirones que quedan.** El log nuevo apunta cada fotograma lento. En 16 GB, casi todos los
> parones largos (41 de 44) pasan con **menos de 1 GB de RAM libre**, con unas 13 veces más fallos de página de lo
> normal: Windows está moviendo memoria al disco. Un probador con un procesador parecido y **32 GB** tiene muchos
> menos. Cerrar programas antes de jugar ayuda; **pasar a 32 GB es lo que más se nota**.

## Requisitos

| | Mínimo (probado) | Recomendado |
|---|---|---|
| Sistema | Windows 10/11 64 bits | Windows 11 |
| Procesador | 6 núcleos con AVX2 (i5-10400F) | 8 núcleos o más |
| Gráfica | NVIDIA RTX de 8 GB (RTX 3070) | NVIDIA RTX de 12 GB o más |
| RAM | **16 GB** | **32 GB** |
| Archivo de paginación | **32 GB** en un SSD | 32 GB en un SSD |
| Disco | SSD, ~10 GB libres para cachés | NVMe |
| Internet | Solo el primer arranque, para descargar DLSS y FSR 3 | |

Y **tu propia copia del título**: la carpeta con su `.exe`.

---

## Instalación

Son **5 pasos**. Los pasos 1 y 2 se hacen **una sola vez** en el PC.

### Paso 1 (una vez): archivo de paginación de 32 GB

Imprescindible con 16 GB de RAM.

1. Pulsa **Inicio**, escribe **Ver la configuración avanzada del sistema** y ábrelo.
2. En *Rendimiento*, pulsa **Configuración** → pestaña **Opciones avanzadas** → en *Memoria virtual*, **Cambiar**.
3. Quita la marca de **Administrar automáticamente el tamaño del archivo de paginación**.
4. Elige tu SSD → **Tamaño personalizado** → inicial **32768** y máximo **32768** → **Establecer** → **Aceptar**.
5. **Reinicia el PC.**

### Paso 2 (una vez, gráficas NVIDIA): modo para desarrolladores

Reduce a la mitad los tirones largos. Está explicado con una captura en
[Modo para desarrolladores de Windows](#modo-para-desarrolladores-de-windows). En resumen: **Configuración →
Sistema → Opciones avanzadas → Modo para desarrolladores → Activado**.

### Paso 3: descargar

1. Descarga **`LowSpec-Hound-windows-x64.zip`** de la [última versión](https://github.com/11izann/LowSpec-Hound/releases/latest).
2. Descomprímelo donde quieras, por ejemplo en `Descargas`. Se crea la carpeta **`LowSpec-Hound`**.

### Paso 4: abrir el lanzador y elegir el juego

1. Abre **`LowSpec-Hound.exe`** (el del logo lila).
   - Si Windows avisa de "editor desconocido": *Más información* → **Ejecutar de todas formas**. Sale porque los
     programas no están firmados.
2. Elige la **carpeta de tu copia del juego**.
3. Responde **Sí** a las preguntas del primer arranque:

   | Pregunta | Qué hace |
   |---|---|
   | ¿Descargar DLSS? | Descarga los archivos de NVIDIA (unos 70 MB) de su GitHub oficial y comprueba su firma. No pueden venir en el zip por su licencia. |
   | ¿Descargar FSR 3? | Descarga los archivos de AMD (unos 30 MB) de su GitHub oficial y comprueba que son los probados. |
   | ¿Dar más margen a la gráfica? | Sube el tiempo que Windows espera antes de reiniciar la gráfica. Pide permiso de administrador. **Reinicia el PC después.** |

4. Pulsa **Recommended settings** (arriba a la derecha) y acepta. Pone los [ajustes probados](#ajustes-del-lanzador).

### Paso 5: jugar

1. Pulsa **PLAY**.
2. **La primera vez** tarda más:
   - Traduce los shaders: unos minutos.
   - Después sale *Compiling pipelines* con muchas horas estimadas.
     - **Gráfica de 8 GB: espera a que pase de unos 3.000 y pulsa Skip: compile while playing.** Si lo dejas
       terminar, la gráfica puede quedarse sin memoria y el juego ir mucho más lento.
     - **Gráfica de 12 GB o más:** dejarlo terminar (2–3 horas, una sola vez) quita tirones en zonas nuevas.
3. Las siguientes veces: abre `LowSpec-Hound.exe` y **PLAY**.

> [!TIP]
> **Antes de jugar, cierra todo lo que no necesites** (navegador, Discord, Steam, launchers…). Con 16 GB, cada GB
> libre son menos tirones.

> [!NOTE]
> **Guardar:** el juego guarda solo al terminar misiones y al cambiar de capítulo; en mitad de una misión no se puede
> guardar. Si se cierra, vuelves al último guardado.

## Si ya tenías una versión anterior

1. **Cierra** el lanzador y el juego.
2. Descarga el zip nuevo y **sustituye** `LowSpec-Hound.exe` y `victory.exe` de tu carpeta por los nuevos (o
   descomprime en una carpeta nueva). **Tus ajustes, tus partidas guardadas y la caché se conservan.**
3. **Activa el modo para desarrolladores** si tienes una gráfica NVIDIA ([cómo](#modo-para-desarrolladores-de-windows)).
4. Abre el lanzador y **borra todo lo que haya en *Further switches*** (el cuadro de abajo). Ya no hace falta
   ninguno de los que se usaban en pruebas, como `MAP_ONCE=0` o `D3D12_BACKGROUND=0`: lo que funcionaba ya viene
   puesto.
5. Pulsa **Recommended settings** y acepta.
6. **PLAY.** La primera vez puede volver a traducir los shaders (unos minutos).

## Modo para desarrolladores de Windows

**Para qué sirve aquí:** el driver de NVIDIA, en segundo plano, abre su caché de shaders (unos **16 GB** para este
juego) y la revisa entera mientras bloquea al juego. Eso provoca parones de varios segundos, sobre todo al cargar
zonas, y llena la RAM. Esta versión le pide a Windows que apague ese trabajo en segundo plano, pero **Windows solo lo
permite con el modo para desarrolladores activado**.

**Resultado en el PC de prueba:** los segundos con un parón de más de 0,3 s bajaron del **11,4 % al 4,6 %**, con los
mismos FPS.

**Cómo activarlo en Windows 11:**

1. Pulsa **Inicio** y abre **Configuración** (o pulsa **Windows + I**).
2. Ve a **Sistema → Opciones avanzadas**. También puedes escribir **desarrollador** en el buscador de Configuración.
3. Baja hasta el apartado **Para programadores**.
4. Activa **Modo para desarrolladores** (el interruptor tiene que poner **Activado**).
5. Windows avisa de que permite instalar aplicaciones de cualquier origen: pulsa **Sí**.
6. No hace falta reiniciar ni tocar nada más de esa página.

<p align="center"><img src="docs/images/modo-desarrollador.png" alt="Configuración de Windows 11, Sistema, Opciones avanzadas: Modo para desarrolladores activado" width="720"></p>

> [!NOTE]
> El modo para desarrolladores permite instalar aplicaciones de fuera de la tienda. Es un ajuste de seguridad de
> Windows: actívalo si estás de acuerdo, y puedes volver a desactivarlo cuando quieras (entonces LowSpec-Hound
> funciona igual, solo que sin esta mejora). Sin él, o con gráficas AMD, el log dice `ok=false` y no cambia nada más.

## Ajustes del lanzador

<p align="center"><img src="docs/images/lanzador-v3.png" alt="El lanzador de LowSpec-Hound con los ajustes recomendados" width="520"></p>

**Recommended settings** los pone con un clic: te enseña qué cambiaría (con lo que tienes ahora entre paréntesis) y
te pide confirmación. Úsalo si has tocado algo y no te acuerdas de cómo estaba.

| Opción | Valor recomendado | Por qué |
|---|---|---|
| Resolution | **1080p class: Series S profile** | El perfil más ligero en memoria de gráfica |
| DLSS | **Balanced** | Buena imagen sin cargar la gráfica |
| Frame Generation | **AMD FSR 3, 2x** | El doble de fotogramas en pantalla, en cualquier gráfica |
| Display | **Fullscreen** | |
| VRAM limit | **Auto** | Lo que Windows da a la gráfica |
| Texture loading | **Auto (all detail)** | *Detail on demand* llena antes la VRAM con 8 GB |
| **Texture quality** | **Reduced** | Texturas grandes a la mitad de tamaño: menos VRAM, llegan antes. *Full* las deja como el juego. |
| **Memory hand-back** | **Off** | Devolver memoria a Windows (idea de VIctory-Neo) sirve en PCs de 32 GB; en 16 GB costó una cuarta parte de los FPS |
| **Draw distance** | **Reduced** | `lodScale` 0.6, `grassLod` 0.3, `smallCullThreshold` 2.0 en los ajustes del propio juego. Guarda el original; *The game's own* lo devuelve. |
| Water | **With its light** | |
| Dark areas | **As tested (0.8)** | Súbelo a 1.0 si lo ves muy oscuro; no afecta al rendimiento |
| Frame rate | **30 fps** | El ritmo del título |
| **Game speed** | **Real time down to 8 fps** | [Sin cámara lenta](#el-juego-ya-no-va-a-cámara-lenta-lo-de-los-8-fps) |
| Process priority | **Normal** | |
| Log | **Full** | Para poder diagnosticar si algo falla |
| Stats panel (F3) | **On** | El [panel de estadísticas](#panel-de-estadísticas-f3) |
| Further switches | **vacío** | |

> [!TIP]
> Con **12 GB de gráfica o más**, prueba *Texture quality: Full*. Con **32 GB de RAM**, prueba *Draw distance: The
> game's own*. Recommended settings te lo recuerda si detecta ese hardware.

`tools\distancia` contiene la versión manual de la distancia reducida (`APLICAR-DISTANCIA.bat` /
`RESTAURAR-DISTANCIA.bat`), por si usas otro lanzador.

## Panel de estadísticas (F3)

<p align="center"><img src="docs/images/panel-f3.png" alt="El panel F3 de LowSpec-Hound, con números de ejemplo" width="500"></p>

Una caja arriba a la izquierda del juego. **F3** la muestra y la oculta mientras juegas. Los números se ponen
**amarillos** cerca de un límite y **rojos** cuando lo pasan.

| Parte | Qué indica |
|---|---|
| **12 REAL / 24 FG** | FPS reales, y los que ves en pantalla con la generación de fotogramas |
| FRAME / 1% / MAX | Lo que dura cada fotograma (ms), el **1 % más lento** en FPS y el fotograma más largo (ms) |
| Línea de ajustes | Consola, DLSS, generación de fotogramas y calidad de texturas |
| Gráfica grande | FPS de los dos últimos minutos (de 0 a 30) |
| **GPU** | VRAM usada / presupuesto, la RAM compartida con la gráfica, y su tiempo ocupada y esperando |
| **CPU** | Uso del juego y del PC entero (con barra), tiempo de preparar cada fotograma y de espera a la gráfica |
| **RAM** | RAM del juego, **RAM libre** (roja por debajo de 1 GB: ahí salen los tirones) y memoria virtual que queda |
| **DRAW** | Dibujos por fotograma y **los que se pierden** (si es alto, coches verdes u objetos que faltan) |
| Gráficas pequeñas | CPU, RAM y VRAM de los dos últimos minutos |
| PANEL … US | Lo que cuesta el propio panel (unos 0,1–0,4 ms) |

> [!TIP]
> Si algo va mal, **una captura con el panel a la vista** es lo más útil para reportarlo.

## Fallos conocidos

| Fallo | Por qué pasa | Estado |
|---|---|---|
| **Tirones** | Sobre todo con 16 GB: casi todos los parones largos pasan con menos de 1 GB de RAM libre | La mitad menos con el [modo para desarrolladores](#modo-para-desarrolladores-de-windows). Con 32 GB, muchos menos |
| **11–13 FPS** con 6 núcleos | La capa gasta unos 60 ms por fotograma preparando el trabajo de la gráfica; el procesador es el límite | El [juego ya va a velocidad real](#el-juego-ya-no-va-a-cámara-lenta-lo-de-los-8-fps) |
| **Algún corte de audio** | Cuando el procesador va al límite, el audio llega tarde | Bastantes menos desde v0.8.2-lowspec.2 |
| **Puntos blancos brillantes** en suelos a la sombra de algunos interiores | Rayos de sombra que no encuentran su geometría | Por arreglar |
| **Coches verdes o grises** y objetos que faltan | Dibujos que se pierden porque su pipeline aún no existe (foxhound #103). Se ve en *DRAW → DROPPED*. | Por arreglar |
| **Bajo el agua se ve oscuro** | La luz del agua de la capa | Por arreglar |
| **Calidad de imagen media-baja** | Texturas reducidas, perfil Series S y distancia reducida: es el precio de que quepa en 8 GB / 16 GB | Con más memoria, usa *Full* |
| **Primera vez en cada escena**: lenta y con objetos que faltan | Compila sus pipelines | Solo la primera vez |

Más soluciones en **[docs/troubleshooting.md](docs/troubleshooting.md)**.

## Reportar un problema

> [!TIP]
> **¿Has probado una versión?** Rellena el **[cuestionario de prueba](https://github.com/11izann/LowSpec-Hound/issues/new?template=feedback.yml)**:
> preguntas tipo test, unos 3 minutos, con capturas y log adjuntos. Así se decide qué se queda en la siguiente versión.

Para un fallo concreto, abre un [issue](https://github.com/11izann/LowSpec-Hound/issues/new/choose) y adjunta:

1. **El log de la partida**: el `lowspec-hound-<fecha>-<hora>.log` más reciente de
   `%LOCALAPPDATA%\LowSpec-Hound\logs\`. El botón **Logs** del lanzador abre esa carpeta. Comprímelo en .zip.
2. **El registro de cierres**, si lo hay: `%LOCALAPPDATA%\victory\data\7952987A\crashes.log`.
3. Una **captura con el [panel F3](#panel-de-estadísticas-f3)** a la vista.
4. Tu **gráfica, RAM, procesador, Windows**, y dónde estabas en el juego.

Sin el log solo podemos adivinar.

## Hoja de ruta

- [x] Distancia de detalle reducida: sin cierres por memoria con 16 GB.
- [x] Guía en español y ajustes probados.
- [x] foxhound **v0.8.2**.
- [x] Texturas en calidad reducida y más tiempo para subirlas.
- [x] Lanzador que se configura solo.
- [x] Panel de estadísticas (F3).
- [x] Menos cortes de audio en procesadores de 6 núcleos.
- [x] **Sin cámara lenta** por debajo de 15 FPS.
- [x] **La mitad de tirones largos** con el modo para desarrolladores.
- [x] Logs que explican cada tirón.
- [ ] Menos uso de RAM, para que los 16 GB den más de sí.
- [ ] Coches verdes y objetos que faltan.
- [ ] Puntos blancos en sombras de interiores.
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
- **VIctory-NVIDIA** (trustno1-coder y sus colaboradores): los scripts que descargan DLSS y FSR 3 de las webs
  oficiales (`tools\descargas`), la prioridad del audio, y los cambios de duckey-dev (#3850, mapeo de memoria) y
  Lyrnc (#3994, memoria de envíos) en los que se basan dos de las mejoras de esta versión.
- **[VIctory-Neo](https://github.com/KyleS98/VIctory-Neo)** (KyleS98 y sus colaboradores): el trabajo del driver
  apagado en NVIDIA, los hilos según los núcleos, la devolución de memoria y la línea de fotogramas lentos del log.
- **[victory-4gb](https://github.com/Dathinel/victory-4gb)** y **[VIctory-Lite](https://github.com/didgori-1121/VIctory-Lite)**:
  los interruptores de procesador y la lista de pasadas omitidas.

La guía original, con todos sus créditos, está en [docs/README-foxhound.md](docs/README-foxhound.md). El historial de
este repositorio conserva cada commit con su autor.

LowSpec-Hound añade:

- el modo de texturas reducidas;
- el lanzador que se configura solo, aplica la distancia reducida y pone los ajustes probados;
- el juego a velocidad real por debajo de 15 FPS;
- el panel de estadísticas en todas las versiones, el logo y el aspecto en pixel art;
- las líneas del log sobre el PC y sobre cada fotograma lento, con RAM libre y fallos de página;
- la documentación en español.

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
- **Tested on:** RTX 3070 8 GB + i5-10400F + 16 GB of RAM: no crashes, 11-13 real fps in the open world, doubled on
  screen with FSR 3.

New in **v0.8.2-lowspec.3**:

- **The world runs at real speed down to 8 fps.** The title moves its world at most 1/15 s a frame, so below 15 fps
  it ran in slow motion (60-75 % at 11-12 fps). That limit is now 1/8 s (launcher option *Game speed*).
- **Half the long hitches on NVIDIA cards** with Windows' Developer Mode on: the driver's background shader work,
  which reads a 16 GB cache file under its lock, is switched off (Windows allows it only in Developer Mode).
- **New look:** a lilac pixel-art launcher with the logo and icon, and a redrawn F3 stats panel (real and
  frame-generated fps, 1 % low, GPU/CPU/RAM/DRAW blocks that turn amber and red near and past their limits).
- **Recommended settings** sets the tested settings in one click.
- Fewer list-translation threads on 6-core CPUs, load-sized send memory, two upstream foxhound fixes.
- A log line for the PC every 5 s and one for each long frame (with free RAM and page faults).
- *Memory hand-back* (from VIctory-Neo, off by default: it helps 32 GB PCs, not 16 GB ones).

Setup: a 32 GB page file (once), Developer Mode on NVIDIA (once), unzip, open `LowSpec-Hound.exe`, choose your game
folder, answer Yes, press **Recommended settings**, then **PLAY**. Updating: replace `LowSpec-Hound.exe` and
`victory.exe`, clear *Further switches*, press **Recommended settings**.

Known issues: stutter on 16 GB PCs (most long hitches come with under 1 GB of free RAM), 11-13 fps on 6 cores,
white sparkles in some shaded interiors, green cars and missing objects (dropped draws), dark underwater view,
medium-low picture quality.

Licence: GPL-3.0-or-later. All credit for the layer goes to foxhound, VIctory, VIctory-NVIDIA, VIctory-Neo and
their contributors.

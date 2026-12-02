# Registro de cambios

Formato basado en [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/).

## [v0.8.2-lowspec.3] - 2026-12-02

### Añadido

- **El juego va a velocidad real hasta los 8 FPS** (opción *Game speed* del lanzador; `VICTORY_SIM_STEP_MAX_MS`,
  125 por defecto, `off` para el del juego).
  - El juego mueve su mundo como mucho 1/15 de segundo por fotograma. Por debajo de 15 FPS iba a cámara lenta: a
    11–12 FPS, al 60–75 % de su velocidad.
  - Ahora el máximo es 1/8 de segundo. Se cambia solo en esa instrucción del juego (`+0x2226045`), que pasa a leer
    el valor nuevo de un hueco vacío justo detrás. La constante original no se toca, por si otro código la usa.
  - Antes de escribir nada se comprueban los bytes del juego con un hash. En otra versión del juego no se toca nada
    y el log lo dice.
- **El trabajo del driver de NVIDIA en segundo plano se apaga** en gráficas NVIDIA (`VICTORY_D3D12_BACKGROUND`:
  `1` lo deja encendido). Idea de [VIctory-Neo](https://github.com/KyleS98/VIctory-Neo).
  - Ese trabajo abre la caché de shaders del driver (unos 16 GB para este juego) y la revisa entera mientras bloquea
    al juego.
  - Windows solo lo permite con el **modo para desarrolladores** activado. Sin él no cambia nada (`ok=false` en el
    log).
  - En el PC de prueba, los segundos con un parón de más de 0,3 s bajaron del 11,4 % al 4,6 %, con los mismos FPS.
- **Panel F3 rediseñado**, en lila y pixel art:
  - el logo de LowSpec-Hound en píxeles;
  - los FPS en grande, reales y con generación de fotogramas (`12 REAL / 24 FG`);
  - la duración del fotograma, el **1 % más lento** (nuevo) y el fotograma más largo;
  - una gráfica de FPS de dos minutos;
  - bloques GPU, CPU, RAM y DRAW con barra de procesador. Los números se ponen **amarillos** cerca de un límite y
    **rojos** al pasarlo; por ejemplo, la RAM libre en rojo por debajo de 1 GB;
  - tres gráficas pequeñas: CPU, RAM y VRAM.

  Se sigue dibujando dos veces por segundo y cuesta lo mismo que antes. Funciona en todos los formatos de pantalla,
  también en HDR.
- **Lanzador en lila y pixel art**: fondo violeta oscuro, el lila en lugar del naranja, el logo y el título
  "LOWSPEC-HOUND" con la misma letra pixel del panel, y el botón PLAY en pixel. El logo es también el icono de la
  ventana y del propio `LowSpec-Hound.exe`.
- **Línea del PC en el log, cada 5 s**: uso de procesador del juego y del PC, RAM del juego, RAM libre, memoria
  virtual que queda, VRAM y memoria compartida, con un aviso si la gráfica se pasa de su presupuesto.
- **Línea por cada fotograma lento en el log** (`victory_gpu::long_frame`; `VICTORY_LONG_FRAMES=0` la quita). Se
  escribe cuando un fotograma dura 1,6 veces lo normal y más de 45 ms, e incluye:
  - en qué se le fue el tiempo: copias, texturas, espera a la gráfica…;
  - **sus fallos de página** y **la RAM libre** en ese momento;
  - los pipelines creados en él.

  Idea de VIctory-Neo, ampliada para PCs de 16 GB.
- **Opción *Memory hand-back*** (apagada por defecto; `VICTORY_LOW_MEMORY=0` la apaga). De VIctory-Neo.
  - Devuelve a Windows la memoria que el juego no usa, cuando falta RAM libre o cuando el juego ocupa demasiado.
  - Sirve en PCs de 32 GB. En 16 GB saltaba cada medio minuto y costó una cuarta parte de los FPS: por eso viene
    apagada.
- **Opción *Game speed*** en el lanzador: *Real time down to 8 fps* (por defecto) o *The title's*.
- **Cuestionario de prueba** en GitHub, para que los probadores cuenten cómo les va cada versión. La lista de
  versiones se actualiza sola con cada release.

### Cambiado

- **Recommended settings pone los ajustes probados**: Series S, DLSS Balanced, AMD FSR 3 2x, Fullscreen, VRAM y
  texturas en Auto, texturas reducidas, Memory hand-back apagado, distancia reducida, agua con luz, zonas oscuras
  0.8, 30 FPS, velocidad real, prioridad normal, log completo y panel encendido.
  - Antes de aplicar enseña qué cambiaría.
  - Avisa si hay 12 GB de gráfica o más (probar texturas *Full*) o 32 GB de RAM (probar la distancia del juego).
  - En NVIDIA recomienda el modo para desarrolladores, y con 16 GB recuerda la paginación y cerrar programas.
- **Series S es la resolución por defecto** en instalaciones nuevas.
- **Menos hilos traduciendo las listas del juego**: una cuarta parte de los hilos del procesador, de 2 a 8. En 6
  núcleos son 3 en vez de 8 (`VICTORY_THIN_THREADS=<n>` pone otro número). Idea de VIctory-Neo: con 8, esos hilos
  peleaban con los del propio juego.
- **Memoria de envíos ajustada** (`VICTORY_SEND_LOAD_SIZED=0`: como antes). Basado en VIctory-NVIDIA #3994:
  - al cargar el mundo, un envío de 2,1 GB ya no crea un buffer de **4 GB**: se crea a su tamaño y no se guarda;
  - los de 64–256 MB suben en pasos de 64 MB;
  - los buffers grandes se sueltan en un hilo aparte, sin parar el envío de fotogramas.
- **Dos arreglos de foxhound**: cuando termina un pipeline solo se despierta a quien lo esperaba, y los rangos de
  memoria en vuelo se unen sin copias.
- **Mapeo de memoria de una vez** (`VICTORY_MAP_ONCE=1`, **apagado** por defecto). Basado en VIctory-NVIDIA #3850.
  En 16 GB metía más parones largos (14,7 % de los segundos frente a 5,8 %).
- Los interruptores nuevos (y `D3D12_BACKGROUND`) ya no obligan a volver a traducir los shaders al cambiarlos.
- README: instalación en 5 pasos, actualización desde una versión anterior, el modo para desarrolladores con
  captura, y la explicación de los 8 FPS.

### Probado

- Equipo: RTX 3070 8 GB, i5-10400F (6 núcleos), 16 GB DDR4, Windows 11 y paginación de 32 GB. Recorrido: Hamlet
  norte, una tienda y un tiroteo, con los ajustes recomendados.
- 11–13 FPS reales y ningún cierre.
- **El mundo va a velocidad real** (antes al 60–75 %).
- Con el modo para desarrolladores: parones de más de 0,3 s en el 4,6 % de los segundos (11,4 % sin él).
- El log nuevo muestra que **41 de 44 parones largos pasan con menos de 1 GB de RAM libre**, con unas 13 veces más
  fallos de página de lo normal. Lo que queda de tirones es sobre todo la RAM.
- Un probador con RTX 3060 12 GB, Ryzen 5 5600G y 32 GB: 12–15,5 FPS, y solo el 8–14 % de fotogramas de más de
  0,1 s.

### Fallos conocidos

- Tirones con 16 GB, por falta de RAM libre. Con 32 GB hay muchos menos.
- 11–13 FPS con 6 núcleos: el procesador es el límite.
- Puntos blancos brillantes en suelos a la sombra de algunos interiores.
- Coches verdes o grises y objetos que faltan (dibujos perdidos).
- Bajo el agua se ve oscuro.

### Descartado tras probarlo

- **Texturas "Potato"** (dos niveles menos desde 512 píxeles): la gráfica se cerró al cargar el mundo. No se incluye.
- **Limitar los FPS a 12** para que sean constantes: la mitad de los fotogramas ya pasan de 83 ms, así que no se
  mantenía.

## [v0.8.2-lowspec.2] - 2026-12-01

### Añadido

- **Panel de estadísticas (F3)** en todas las versiones. En foxhound solo estaba en la de diagnóstico.
  - Es una caja arriba a la izquierda con los números de la partida:
    - FPS, duración del fotograma y el más largo;
    - los ajustes en uso;
    - dibujos por fotograma y los que se pierden;
    - el tiempo del procesador y el de la gráfica;
    - el uso de procesador del juego y del PC;
    - la RAM, la RAM libre y lo que queda de memoria virtual;
    - la memoria de la gráfica y la compartida.
  - Incluye gráficas de los dos últimos minutos: FPS, procesador, RAM y VRAM.
  - **F3** lo muestra y lo oculta. Se controla con la opción *Stats panel (F3)* del lanzador, activada por defecto.
  - Una captura del panel es lo mejor para reportar un problema.
- **Prioridad del decodificador de audio** (`VICTORY_XMA_PRIORITY`, por defecto la más alta).
  - El hilo que decodifica el audio ya no se queda sin procesador detrás de los hilos de ayuda de la gráfica.
  - Idea de [VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA) (#1970, #4171).

### Cambiado

- **Menos carga en procesadores de 6 núcleos.** El lanzador activa interruptores que foxhound ya tenía y que otros
  proyectos midieron en PCs de 16 GB:
  - `VICTORY_FILL_TITLE=1` y `VICTORY_PLACED_READS=1`, de
    [victory-4gb](https://github.com/Dathinel/victory-4gb) y [VIctory-Lite](https://github.com/didgori-1121/VIctory-Lite);
  - `VICTORY_CARD_AWAKE=0`;
  - `VICTORY_HELPER_PRIORITY=0`: los hilos de ayuda dejan sitio al juego y al audio.
- Se omiten **41 pasadas de trazado de rayos de personajes** (`bvh_skinning`), que apenas se notan en pantalla.
  La lista viene de victory-4gb.
- Las pasadas de luz de interiores **se mantienen**: sin ellas los interiores salían blancos.
- Las ranuras de textura que el juego vacía muestran un gris neutro en vez de ceros (`VICTORY_UNMAKE_NEUTRAL`).

### Probado

- Equipo: RTX 3070 8 GB, i5-10400F, 16 GB DDR4, Windows 11 y paginación de 32 GB.
- Dónde: en el mundo abierto, con los ajustes de [la captura](docs/images/ajustes-probados.png)
  (*Texture quality: Full*).
- Comparado con v0.8.2-lowspec.1 con los mismos ajustes:
  - FPS reales: **11,6 → 13,0** (+12 %);
  - tiempo de procesador por fotograma: 63 → 58 ms;
  - copias de memoria por fotograma: 31 → 28 ms;
  - **audio con bastantes menos cortes**;
  - interiores bien iluminados;
  - 0 fallos de memoria y ningún cierre.
- Los tirones largos (más de 0,3 s) siguen como antes: aparecen en el 5 % de los segundos.

### Fallos conocidos

- Tirones: el procesador sigue al límite (70–90 % de uso con 6 núcleos).
- **Puntos blancos brillantes** en suelos a la sombra de algunos interiores, como la casa de Jason.
- **Coches verdes o grises** y objetos que faltan en algunos interiores.
  - Son dibujos que se pierden porque su pipeline aún no existe (foxhound #103).
- Con 16 GB la RAM va justa: en ciudad quedan 0,1–3 GB libres. Usa la paginación de 32 GB.

## [v0.8.2-lowspec.1] - 2026-11-30

### Base

- [foxhound v0.8.2](https://github.com/readmet3xt-lab/foxhound): menos carga de procesador, partículas que antes
  faltaban, agua arreglada, mandos de PlayStation.

### Añadido

- **Texturas en calidad reducida** (`VICTORY_TEXTURE_SKIP_LEVELS=1`, opción *Texture quality* del lanzador).
  - Afecta a las texturas comprimidas 2D de 1024 píxeles o más que rellena el juego.
  - Se cargan desde su segundo nivel: la mitad de ancho y alto, la cuarta parte de memoria.
  - Nunca toca los destinos de render, la profundidad ni las texturas de escritura.
- **Lanzador `LowSpec-Hound.exe`**, que se configura solo en el primer arranque:
  - crea la carpeta de caché junto a él;
  - descarga DLSS (NVIDIA) y FSR 3 (AMD) de sus GitHub oficiales, si aceptas. Usa los scripts de
    [VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA), que comprueban las firmas y las huellas;
  - activa AMD FSR 3 ×2 en gráficas sin la generación de fotogramas de NVIDIA (RTX 20/30);
  - sube el tiempo que Windows espera antes de reiniciar la gráfica (TDR), si aceptas.
- Opción **Draw distance**: la distancia reducida se escribe sola en el `settings.xml` del juego antes de cada
  partida, y después de la primera. Guarda el original y *The game's own* lo devuelve.
- `LEEME.txt` con la instalación en 3 pasos.

### Cambiado

- La subida de texturas tiene 16 ms por fotograma en vez de 8 (`VICTORY_TEXSPK_PASS_MS`).
- El lanzador guarda sus ajustes y logs en `%LOCALAPPDATA%\LowSpec-Hound`. Los logs se llaman
  `lowspec-hound-<fecha>.log`.
- El aviso de "Recommended settings" de foxhound ya no sale en el primer arranque. El botón sigue en el lanzador.

### Probado

- RTX 3070 8 GB, i5-10400F, 16 GB DDR4, Windows 11, paginación de 32 GB, en el mundo abierto.
- 0 fallos de memoria y ningún cierre.
- Las texturas pendientes se ponen al día en segundos; antes tardaban minutos.
- FPS reales: 10–23, con FSR 3 ×2 en pantalla.

### Fallos conocidos

- Tirones, a veces sensación de cámara lenta, y microcortes de audio: el procesador va al límite.
- Calidad de imagen media-baja y algún parpadeo de texturas en zonas nuevas.

## [v0.8.1-lowspec.1] - 2026-11-30

Primera versión de LowSpec-Hound.

### Base

- Código de la capa: [foxhound](https://github.com/readmet3xt-lab/foxhound) sin cambios, commit `39e33eb0`
  (2026-11-30, entre v0.8.1 y v0.8.2).

### Añadido

- `tools/distancia`: aplica en el `settings.xml` del propio juego una distancia de detalle reducida, con copia del
  original y script para restaurarlo.
  - `lodScale` 0.6
  - `grassLod` 0.3
  - `smallCullThreshold` 2.0
- Guía de instalación y [solución de problemas](docs/troubleshooting.md) en español, y resumen en inglés.
- Plantillas de issues para reportar fallos con sus logs.

### Probado

- RTX 3070 8 GB, i5-10400F, 16 GB DDR4, Windows 11, archivo de paginación de 32 GB.
- Una hora seguida sin fallos de memoria, desde el principio hasta el mundo abierto.
- FPS reales: 20–30 en interiores y 9–15 en mundo abierto, con FSR 3 ×2 en pantalla.

### Fallos conocidos

- Texturas que llegan tarde en mundo abierto: negras, ruido de colores, árboles azules.
- Pocos FPS en mundo abierto con procesadores de 6 núcleos.

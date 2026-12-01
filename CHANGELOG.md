# Registro de cambios

Formato basado en [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/).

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

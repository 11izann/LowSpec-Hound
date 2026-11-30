# Registro de cambios

Formato basado en [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/).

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

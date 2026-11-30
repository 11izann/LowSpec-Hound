# Registro de cambios

Formato basado en [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/).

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

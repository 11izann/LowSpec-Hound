# Solución de problemas

Para PCs de 8 GB de VRAM y 16 GB de RAM. Si tu problema no está aquí, [abre un issue](https://github.com/11izann/LowSpec-Hound/issues/new/choose)
con el log (ver [Reportar un problema](../README.md#reportar-un-problema)).

## Dónde están los archivos

Pega estas rutas en la barra de direcciones del Explorador de archivos:

| Qué | Dónde |
|---|---|
| Logs del lanzador y de la capa | `%LOCALAPPDATA%\LowSpec-Hound\logs`. También se abre con el botón **Logs** del lanzador. |
| Ajustes del lanzador | `%LOCALAPPDATA%\LowSpec-Hound\launcher.ini` |
| Caché, DLSS y FSR 3 | Carpetas `cache`, `nvidia-sdk` (o `streamline`) y `fidelityfx`, junto a `LowSpec-Hound.exe` |
| Partidas guardadas (perfil 1) | `%LOCALAPPDATA%\victory\data\7952987A\saves` |
| Ajustes del juego (`settings.xml`) | `%LOCALAPPDATA%\victory\data\7952987A\storage\settings` |
| Registro de cierres | `%LOCALAPPDATA%\victory\data\7952987A\crashes.log` |

> **Haz una copia de la carpeta `saves`** de vez en cuando. Si algo se rompe, recuperas tu progreso.

## El juego se cierra al llegar a ciertas zonas

En el log, poco antes del cierre, salen muchas líneas `no upload buffer ... 0x8007000E` y al final
`host GPU device removed`. **No es que la gráfica falle: se ha quedado sin memoria.**

1. En el lanzador, comprueba **Draw distance: Reduced** y **Texture quality: Reduced**.
   - La distancia se aplica sola antes de cada partida y después de la primera, que es cuando el juego crea su archivo de ajustes.
   - Si es tu primera partida, ciérrala al llegar al menú y vuelve a pulsar Play.
2. **Texture loading** debe estar en **Auto (all detail)**. *Detail on demand* llena antes la VRAM.
3. ¿Tienes el **archivo de paginación de 32 GB**? Mira [Antes de nada](../README.md#antes-de-nada-archivo-de-paginación-de-32-gb).
4. Cierra todo lo que no necesites mientras juegas, sobre todo los navegadores: pueden gastar varios GB.
5. Con 16 GB el margen es pequeño. **La solución definitiva es pasar a 32 GB de RAM.**

## Se ve todo negro, con ruido de colores o con árboles azules

Son texturas que todavía no han llegado a la gráfica.

- Comprueba **Texture quality: Reduced**: con texturas a tamaño completo, en 8 GB llegan mucho más tarde.
- En zonas nuevas puede verse algún parpadeo suelto los primeros segundos. Es normal.

## Va a tirones, parece cámara lenta, o el audio tiene microcortes

Es el procesador, no la gráfica. La capa usa mucho procesador traduciendo la memoria de la consola. Con 6 núcleos
(i5-10400F) va al límite en mundo abierto, y el audio llega tarde cuando eso pasa.

- Deja **Frame rate en 30 fps**; más no se alcanza y empeora los tirones.
- Cierra programas en segundo plano.
- La **primera vez** en cada zona va peor mientras compila pipelines (ver más abajo).
- Mejora con cada versión de foxhound: está en la [hoja de ruta](../README.md#hoja-de-ruta).

## La intro o una escena se queda congelada pero el audio sigue

La capa está compilando los *pipelines* de esa escena. Pasa la primera vez que la ves.

- **Espera 1–2 minutos sin cerrar.** Luego sigue sola.
- Lo que ya se ha compilado se guarda, así que cada arranque es más rápido.

## La pantalla de carga dice "Compiling pipelines ... 166 minutes left"

Compila **todos** los pipelines del juego (más de 80.000). Primero hace los que ya usaste antes.

- **Espera a que pase de unos 3.000 y pulsa Skip**: juegas ya, y los demás se compilan cuando hagan falta.
- **Déjalo terminar** una vez (2–3 horas): no vuelve a salir hasta que actualices LowSpec-Hound o el driver.
- Vuelve a salir con cada versión nueva, porque cambia la traducción de los shaders.

## El primer arranque no descargó DLSS o FSR 3

- Comprueba la conexión a Internet. Los archivos vienen de GitHub (NVIDIA-RTX/Streamline y GPUOpen FidelityFX-SDK).
- Si dijiste que no, vuelve a preguntártelo así: cierra el lanzador, borra la línea `lowspec_setup=1` de
  `%LOCALAPPDATA%\LowSpec-Hound\launcher.ini` y ábrelo otra vez.
- También puedes elegir la carpeta a mano en **Streamline folder**, o poner los dos `.dll` de AMD en una carpeta
  `fidelityfx` junto a `victory.exe`.

## DLSS aparece en gris en el lanzador

Falta la carpeta de **Streamline**, o no contiene `sl.interposer.dll`. Mira el apartado anterior.

## FSR 3 no aparece o no hace nada

1. Comprueba que la carpeta **`fidelityfx`** está junto a `victory.exe`.
2. Comprueba que contiene `amd_fidelityfx_loader_dx12.dll` y `amd_fidelityfx_framegeneration_dx12.dll`.
3. Con el perfil Series X, FSR 3 necesita DLSS activado. Con el perfil Series S funciona igual.

## "Editor desconocido" al abrir LowSpec-Hound.exe

Sale porque los programas no están firmados digitalmente.

- Pulsa *Más información* → **Ejecutar de todas formas**.
- Si prefieres no fiarte, compílalos tú mismo: [Compilar desde el código](../README.md#compilar-desde-el-código).

## No puedo guardar

El juego no deja guardar en mitad de una misión. Guarda solo:

- al terminar una misión;
- al cambiar de capítulo o de personaje;
- en los puntos de guardado, como la casa del personaje.

Busca el icono de guardado en una esquina de la pantalla.

## Quiero deshacer todos los cambios

- **Distancia:** en el lanzador, **Draw distance → The game's own**. Pone el `settings.xml` original en la siguiente partida.
- **Archivo de paginación:** vuelve a marcar *Administrar automáticamente* en Memoria virtual.
- **TDR:** en PowerShell como administrador, ejecuta estos dos comandos:

  ```powershell
  reg delete "HKLM\SYSTEM\CurrentControlSet\Control\GraphicsDrivers" /v TdrDelay /f
  ```

  ```powershell
  reg delete "HKLM\SYSTEM\CurrentControlSet\Control\GraphicsDrivers" /v TdrDdiDelay /f
  ```

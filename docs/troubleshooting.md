# Solución de problemas

Para PCs de 8 GB de VRAM y 16 GB de RAM. Si tu problema no está aquí, [abre un issue](https://github.com/11izann/LowSpec-Hound/issues/new/choose)
con el log (ver [Reportar un problema](../README.md#reportar-un-problema)).

## Dónde están los archivos

Pega estas rutas en la barra de direcciones del Explorador de archivos:

| Qué | Dónde |
|---|---|
| Logs del lanzador y de la capa | `%LOCALAPPDATA%\foxhound\logs` |
| Ajustes del lanzador | `%LOCALAPPDATA%\foxhound\launcher.ini` |
| Partidas guardadas (perfil 1) | `%LOCALAPPDATA%\victory\data\7952987A\saves` |
| Ajustes del juego (`settings.xml`) | `%LOCALAPPDATA%\victory\data\7952987A\storage\settings` |
| Registro de cierres | `%LOCALAPPDATA%\victory\data\7952987A\crashes.log` |

> **Haz una copia de la carpeta `saves`** de vez en cuando. Si algo se rompe, recuperas tu progreso.

## El juego se cierra al llegar a ciertas zonas

En el log, poco antes del cierre, salen muchas líneas `no upload buffer ... 0x8007000E` y al final
`host GPU device removed`. **No es que la gráfica falle: se ha quedado sin memoria.**

1. ¿Aplicaste **`tools\distancia\APLICAR-DISTANCIA.bat`**?
   - Debe decir `Aplicado` y mostrar `lodScale = 0.600000`.
   - Si dice que no encuentra `settings.xml`, arranca el juego hasta el menú principal y vuelve a ejecutarlo.
2. **Texture loading** en el lanzador: debe estar en **Auto (all detail)**. *Detail on demand* llena antes la VRAM.
3. ¿Tienes el **archivo de paginación de 32 GB**? Mira el [paso 1 del README](../README.md#1-preparar-windows).
4. Con 16 GB el margen es pequeño. **La solución definitiva es pasar a 32 GB de RAM.**

## Se ve todo negro, con ruido de colores o con árboles azules

Son texturas que todavía no han llegado a la gráfica.

- Es un fallo conocido en mundo abierto, sobre todo al llegar a zonas nuevas.
- Suele arreglarse solo al cabo de un rato quieto o al volver a pasar por la zona.
- Está en la [hoja de ruta](../README.md#hoja-de-ruta).

## La intro o una escena se queda congelada pero el audio sigue

La capa está compilando los *pipelines* de esa escena. Pasa la primera vez que la ves.

- **Espera 1–2 minutos sin cerrar.** Luego sigue sola.
- Para evitarlo, deja terminar alguna vez la pantalla *Compiling pipelines* del lanzador.
- Lo que ya se ha compilado se guarda, así que cada arranque es más rápido.

## La pantalla de carga dice "Compiling pipelines ... 114 minutes left"

Compila **todos** los pipelines del juego (más de 80.000). Primero hace los que ya usaste antes.

- **Skip**: juegas ya, y los demás se compilan cuando hagan falta.
- **Dejarlo terminar** una vez: no vuelve a pasar hasta que actualices foxhound o el driver.

## DLSS aparece en gris en el lanzador

Falta la carpeta de **Streamline**, o no contiene `sl.interposer.dll`.

- Elige en **Streamline folder** la carpeta `bin\x64` del SDK, o la copia que pusiste en `LowSpec-Hound\Streamline`.
- La ruta tiene que acabar en la carpeta que contiene los `.dll`.

## FSR 3 no aparece o no hace nada

1. Comprueba que la carpeta **`fidelityfx`** está junto a `victory.exe`.
2. Comprueba que contiene `amd_fidelityfx_loader_dx12.dll` y `amd_fidelityfx_framegeneration_dx12.dll`.
3. Con el perfil Series X, FSR 3 necesita DLSS activado. Con el perfil Series S funciona igual.

## "Editor desconocido" al abrir Foxhound.exe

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

- **Distancia:** `tools\distancia\RESTAURAR-DISTANCIA.bat`.
- **Archivo de paginación:** vuelve a marcar *Administrar automáticamente* en Memoria virtual.
- **TDR:** en PowerShell como administrador, ejecuta estos dos comandos:

  ```powershell
  reg delete "HKLM\SYSTEM\CurrentControlSet\Control\GraphicsDrivers" /v TdrDelay /f
  ```

  ```powershell
  reg delete "HKLM\SYSTEM\CurrentControlSet\Control\GraphicsDrivers" /v TdrDdiDelay /f
  ```

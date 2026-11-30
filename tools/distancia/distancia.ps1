# Baja la distancia de detalle del juego en su propio archivo de ajustes (settings.xml),
# o la deja como estaba. Lowers the title's detail distance in its own settings file,
# or puts it back.
#
#   distancia.ps1            aplica / apply
#   distancia.ps1 -Restaurar deja el original / restore the original
#
# Valores que dejaron jugar una hora seguida sin fallos de memoria en un PC con una
# RTX 3070 8 GB y 16 GB de RAM (2026-11-30). Values that gave a one-hour run with no
# out-of-memory failures on an RTX 3070 8 GB with 16 GB of RAM.
param([switch]$Restaurar)

$valores = [ordered]@{
    'lodScale'           = '0.600000'   # 1.0: distancia de detalle / detail distance
    'grassLod'           = '0.300000'   # 0.8: hierba / grass
    'smallCullThreshold' = '2.000000'   # 1.0: objetos pequeños lejanos / small far objects
}

# Perfil 1 en victory\data, los demás en victory\data-profileN (lanzador de foxhound).
$raiz = Join-Path $env:LOCALAPPDATA 'victory'
$archivos = @(Get-ChildItem $raiz -Directory -Filter 'data*' -ErrorAction SilentlyContinue |
    ForEach-Object { Get-ChildItem $_.FullName -Recurse -Filter 'settings.xml' -ErrorAction SilentlyContinue } |
    Where-Object { $_.Directory.Name -eq 'settings' })

if ($archivos.Count -eq 0) {
    Write-Host "No encuentro settings.xml del juego en $raiz."
    Write-Host "Abre el juego una vez con foxhound (hasta el menu) y vuelve a ejecutar esto."
    Write-Host "No settings.xml found: start the title once, then run this again."
    return
}

foreach ($f in $archivos) {
    $copia = "$($f.FullName).original"
    if ($Restaurar) {
        if (Test-Path $copia) {
            Copy-Item $copia $f.FullName -Force
            Write-Host "Restaurado / restored: $($f.FullName)"
        } else {
            Write-Host "Sin copia que restaurar / no backup: $($f.FullName)"
        }
        continue
    }
    if (-not (Test-Path $copia)) { Copy-Item $f.FullName $copia }
    $texto = [IO.File]::ReadAllText($f.FullName)
    foreach ($k in $valores.Keys) {
        $texto = $texto -replace "<$k value=""[^""]*""", "<$k value=""$($valores[$k])"""
    }
    [xml]$texto | Out-Null   # que siga siendo XML valido / still valid XML
    [IO.File]::WriteAllText($f.FullName, $texto, (New-Object Text.UTF8Encoding $false))
    Write-Host "Aplicado / applied: $($f.FullName)"
    foreach ($k in $valores.Keys) { Write-Host "  $k = $($valores[$k])" }
}
Write-Host ""
Write-Host "No cambies los graficos en el menu del juego: podria reescribir el archivo."
Write-Host "Do not change graphics in the title's own menu: it may rewrite the file."

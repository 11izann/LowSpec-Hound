# Builds the launcher (launcher\Launcher.cs) into target\launcher\LowSpec-Hound.exe with the C# compiler of the
# .NET Framework that Windows 10 and 11 have; nothing to install.
#   .\scripts\build-launcher.ps1
#   .\scripts\build-launcher.ps1 -Package     also builds victory.exe (profile dist: one optimized unit, x86-64-v3; without this PC's paths in it)
#                                             and puts both, the tools, the guides and the licence into
#                                             target\LowSpec-Hound and LowSpec-Hound-windows-x64.zip
param([switch]$Package)
$ErrorActionPreference = 'Stop'
$repo = Split-Path $PSScriptRoot -Parent
$csc = Join-Path $env:WINDIR 'Microsoft.NET\Framework64\v4.0.30319\csc.exe'
if (-not (Test-Path $csc)) { throw "No $csc (the .NET Framework 4 compiler)." }
$out = Join-Path $repo 'target\launcher'
New-Item -ItemType Directory -Force $out | Out-Null
$exe = Join-Path $out 'LowSpec-Hound.exe'
& $csc -nologo -target:winexe -platform:x64 -optimize+ "-out:$exe" -r:System.dll -r:System.Drawing.dll -r:System.Windows.Forms.dll (Join-Path $repo 'launcher\Launcher.cs')
if ($LASTEXITCODE -ne 0) { throw 'the launcher did not compile' }
# The logo as the executable's icon: the launcher writes it from its own dots, then is built again with it.
$ico = Join-Path $out 'logo.ico'
& $exe --write-icon $ico | Out-Null
if (Test-Path $ico) {
    & $csc -nologo -target:winexe -platform:x64 -optimize+ "-out:$exe" "-win32icon:$ico" -r:System.dll -r:System.Drawing.dll -r:System.Windows.Forms.dll (Join-Path $repo 'launcher\Launcher.cs')
    if ($LASTEXITCODE -ne 0) { throw 'the launcher did not compile with its icon' }
}
"built $exe"
if ($Package) {
    # The layer, built here so that no path of this PC is left in the program (the compiler writes source paths
    # into it for its error messages): into a target folder of its own, so the usual one keeps its build.
    $env:RUSTFLAGS = "--remap-path-prefix=$($env:USERPROFILE)=~ --remap-path-prefix=$repo=. -C target-cpu=x86-64-v3"
    Push-Location $repo
    # (cargo writes its progress to the error stream: that must not end this script)
    $ErrorActionPreference = 'Continue'
    try { & cargo build --profile dist --locked -p victory --target-dir (Join-Path $repo 'target\dist'); $built = $LASTEXITCODE }
    finally { Pop-Location; Remove-Item Env:RUSTFLAGS; $ErrorActionPreference = 'Stop' }
    if ($built -ne 0) { throw 'the layer did not build' }
    $victory = Join-Path $repo 'target\dist\dist\victory.exe'
    $dir = Join-Path $repo 'target\LowSpec-Hound'
    Remove-Item -Recurse -Force $dir -ErrorAction SilentlyContinue
    New-Item -ItemType Directory -Force $dir | Out-Null
    Copy-Item $exe, $victory $dir
    Copy-Item (Join-Path $repo 'launcher\README.txt') $dir
    Copy-Item (Join-Path $repo 'LICENSE') $dir
    # LowSpec-Hound: the tools (draw distance; the scripts that fetch NVIDIA's and AMD's files from their own
    # GitHub, run by the launcher) and the quick guide.
    Copy-Item -Recurse (Join-Path $repo 'tools') $dir
    Copy-Item (Join-Path $repo 'launcher\LEEME.txt') $dir
    # Windows-10-Patch: the Agility SDK runtime beside victory.exe (see apps\victory\src\agility.rs)
    $agility = Join-Path $repo 'agility\D3D12'
    if (Test-Path $agility) { Copy-Item -Recurse $agility $dir }
    $zip = Join-Path $repo 'target\LowSpec-Hound-windows-x64.zip'
    Remove-Item $zip -ErrorAction SilentlyContinue
    Compress-Archive -Path $dir -DestinationPath $zip
    Get-ChildItem $dir, $zip | ForEach-Object { '{0,12:N0}  {1}  {2}' -f $_.Length, (Get-FileHash $_.FullName -Algorithm SHA256).Hash, $_.Name }
}

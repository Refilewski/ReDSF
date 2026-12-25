# Buduje silnik: target\release\dsf.exe (gra) i check.exe (testy). Bez pobierania i bez Windows SDK:
# biblioteki importu bierze z Windhawka, a start programu (msvcrt.lib, vcruntime.lib) z Visual Studio.
$ErrorActionPreference = "Stop"
$lib = Join-Path $PSScriptRoot "target\winlib"
$mingw = "$env:ProgramFiles\Windhawk\Compiler\x86_64-w64-mingw32\lib"
if (-not (Test-Path "$lib\ok")) {
    if (-not (Test-Path $mingw)) { throw "Brak kompilatora Windhawka: $mingw" }
    $vc = Get-ChildItem "$env:ProgramFiles\Microsoft Visual Studio\*\*\VC\Tools\MSVC\*\lib\x64\msvcrt.lib" | Sort-Object FullName | Select-Object -Last 1
    if (-not $vc) { throw "Brak msvcrt.lib z Visual Studio (VC\Tools\MSVC)" }
    New-Item -ItemType Directory -Force $lib | Out-Null
    foreach ($n in "kernel32", "ntdll", "userenv", "ws2_32", "dbghelp", "synchronization", "user32", "gdi32", "opengl32", "ucrt") {
        Copy-Item "$mingw\lib$n.a" "$lib\$n.lib"
    }
    Copy-Item $vc.FullName, (Join-Path $vc.DirectoryName "vcruntime.lib") $lib
    New-Item -ItemType File "$lib\ok" | Out-Null
}
Push-Location $PSScriptRoot   # .cargo\config.toml działa tylko z tego folderu
try { cargo build --release --offline @args; if ($LASTEXITCODE) { throw "cargo: kod $LASTEXITCODE" } } finally { Pop-Location }

# Buduje silnik: target\release\dsf.exe (gra) i check.exe (testy). Bez pobierania i bez Windows SDK:
# biblioteki importu bierze z Windhawka, a start programu (libcmt.lib, libvcruntime.lib) z Visual Studio.
$ErrorActionPreference = "Stop"
$lib = Join-Path $PSScriptRoot "target\winlib"
$mingw = "$env:ProgramFiles\Windhawk\Compiler\x86_64-w64-mingw32\lib"
if (-not (Test-Path "$lib\ok2")) {
    if (-not (Test-Path $mingw)) { throw "Brak kompilatora Windhawka: $mingw" }
    $vc = Get-ChildItem "$env:ProgramFiles\Microsoft Visual Studio\*\*\VC\Tools\MSVC\*\lib\x64\msvcrt.lib" | Sort-Object FullName | Select-Object -Last 1
    if (-not $vc) { throw "Brak msvcrt.lib z Visual Studio (VC\Tools\MSVC)" }
    New-Item -ItemType Directory -Force $lib | Out-Null
    foreach ($n in "kernel32", "ntdll", "userenv", "ws2_32", "dbghelp", "synchronization", "user32", "gdi32", "ucrt") {
        Copy-Item "$mingw\lib$n.a" "$lib\$n.lib"
    }
    Copy-Item (@("msvcrt.lib", "vcruntime.lib", "libcmt.lib", "libvcruntime.lib") | ForEach-Object { Join-Path $vc.DirectoryName $_ }) $lib
    New-Item -ItemType File "$lib\ok2" | Out-Null
}
# shadery: src\shaders -> target\spv. Kompilator z Vulkan SDK (vulkan.lunarg.com), wersja "dalej" (FORWARD) i mapa (MAP) z tych samych plikow
$sdk = Get-ChildItem "$env:USERPROFILE\VulkanSDK\*\Bin\glslc.exe", "C:\VulkanSDK\*\Bin\glslc.exe" -ErrorAction SilentlyContinue | Sort-Object FullName | Select-Object -Last 1
if (-not $sdk) { throw "Brak Vulkan SDK (glslc.exe) w $env:USERPROFILE\VulkanSDK" }
$from = Join-Path $PSScriptRoot "src\shaders"; $to = Join-Path $PSScriptRoot "target\spv"; New-Item -ItemType Directory -Force $to | Out-Null
$shared = (Get-ChildItem "$from\*.glsl" | Measure-Object LastWriteTime -Maximum).Maximum
$jobs = foreach ($f in Get-ChildItem "$from\*.vert", "$from\*.frag", "$from\*.comp") {
    $kinds = @(@($f.Name)); if ($f.Name -in "city.frag", "car.frag") { $kinds += , @("$($f.Name).forward", "-DFORWARD"); if ($f.Name -eq "car.frag") { $kinds += , @("$($f.Name).rays", "-DFORWARD", "-DTRACE") } } elseif ($f.Name -eq "light.comp") { $kinds += , @("$($f.Name).trace", "-DTRACE"); $kinds += , @("$($f.Name).near", "-DNEAR") } elseif ($f.Name -eq "sprite.frag") { $kinds += , @("$($f.Name).map", "-DMAP") }
    foreach ($k in $kinds) {
        $k = @($k); $out = "$to\$($k[0]).spv"; if ((Test-Path $out) -and (Get-Item $out).LastWriteTime -gt $f.LastWriteTime -and (Get-Item $out).LastWriteTime -gt $shared) { continue }
        Start-Process $sdk.FullName -ArgumentList (@("--target-env=vulkan1.3", "-O") + @($k | Select-Object -Skip 1) + @("`"$($f.FullName)`"", "-o", "`"$out`"")) -NoNewWindow -PassThru | ForEach-Object { $null = $_.Handle; $_ }
    }
}
foreach ($j in $jobs) { $j.WaitForExit(); if ($j.ExitCode) { $bad = $true } }
if ($bad) { throw "Blad w shaderach" }
# Dzialajacego programu nie da sie nadpisac, ale mozna zmienic mu nazwe. Otwarte okno samo zauwazy nowy dsf.exe i wlaczy go w tym samym miejscu.
$out = Join-Path $PSScriptRoot "target\release"; $exe = "$out\dsf.exe"
if (Test-Path $exe) {
    Get-ChildItem $out -Recurse -Filter "dsf-stary-*.exe" | Remove-Item -ErrorAction SilentlyContinue
    $new = (Get-ChildItem "$PSScriptRoot\src", $to, "$PSScriptRoot\Cargo.toml" -Recurse -File | Measure-Object LastWriteTime -Maximum).Maximum
    if ($new -gt (Get-Item $exe).LastWriteTime) { foreach ($f in Get-ChildItem $out -Recurse -Filter dsf.exe) { try { [IO.File]::Open($f.FullName, "Open", "ReadWrite", "None").Close() } catch { Rename-Item $f.FullName "dsf-stary-$((Get-Date).Ticks).exe" } } }
}
Push-Location $PSScriptRoot   # .cargo\config.toml działa tylko z tego folderu
try { cargo build --release --offline @args; if ($LASTEXITCODE) { throw "cargo: kod $LASTEXITCODE" } } finally { Pop-Location }

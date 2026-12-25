# Buduje moda (x86) i jego testy do mod\build bez Windows SDK w systemie: kompilator z Visual Studio 18,
# naglowki i biblioteki z %USERPROFILE%\winsdk (paczki NuGet Microsoft.Windows.SDK.CPP, .x86, .x64, 10.0.26100.9457).
# Nie rusza dsf-enhanced\build ani dist (build.ps1 autora je kasuje). Wgranie: install-postfx-test.ps1 -AsiOnly -Asi mod\build\dsf_enhanced.asi
param([switch]$BezTestow)
$ErrorActionPreference = 'Stop'
$mod = Split-Path $PSScriptRoot; $src = "$mod\dsf-enhanced"; $out = "$mod\build"
$sdk = "$env:USERPROFILE\winsdk\c"; $wer = '10.0.26100.0'
$vc = (Get-ChildItem "$env:ProgramFiles\Microsoft Visual Studio\*\*\VC\Tools\MSVC\*" -Directory | Sort-Object Name | Select-Object -Last 1).FullName
if (-not $vc) { throw 'Brak kompilatora Visual Studio.' }
if (-not (Test-Path "$sdk\Include\$wer\um\windows.h")) { throw "Brak naglowkow Windows w $sdk." }
New-Item -ItemType Directory -Force $out, "$out\redirect" | Out-Null
$env:INCLUDE = "$vc\include;" + (('ucrt', 'um', 'shared', 'winrt' | ForEach-Object { "$sdk\Include\$wer\$_" }) -join ';')
$env:LIB = "$vc\lib\x86;$sdk\ucrt\x86;$sdk\um\x86"
$env:PATH = "$vc\bin\Hostx64\x86;$vc\bin\Hostx64\x64;$env:PATH"
$t = "$src\tests"; $gra = Join-Path (Split-Path $mod) 'Driver San Francisco\Driver.exe'
function New-Cel($nazwa, $plik, $wynik, $opcje = @(), $koniec = @(), $arg = $null) { [pscustomobject]@{ Nazwa = $nazwa; Plik = $plik; Wynik = $wynik; Opcje = $opcje; Koniec = $koniec; Arg = $arg } }
$cele = @(
  New-Cel 'mod' "$src\src\dsf_enhanced.cpp" "$out\dsf_enhanced.asi" @('/MT', '/LD') @('user32.lib', 'd3d9.lib', 'dxguid.lib', '/link', '/MACHINE:X86', "/MAP:$out\dsf_enhanced.map")
  if (-not $BezTestow) {
    New-Cel 'cinematic_fit' "$t\cinematic_fit_test.cpp" "$out\cinematic_fit_test.exe" -arg @()
    New-Cel 'fov_sites' "$t\fov_sites_test.cpp" "$out\fov_sites_test.exe" -arg @($gra)
    New-Cel 'vs_jitter' "$t\vs_jitter_test.cpp" "$out\vs_jitter_test.exe" -koniec @('d3d9.lib', 'user32.lib') -arg @()
    New-Cel 'postfx' "$t\postfx_test.cpp" "$out\postfx_test.exe" -arg @()
    New-Cel 'window_parallax' "$t\window_parallax_test.cpp" "$out\window_parallax_test.exe" -koniec @('d3d9.lib', 'user32.lib') -arg @()
    New-Cel 'menu' "$t\menu_test.cpp" "$out\menu_test.exe" -arg @("$out\menu_preview.bmp")
    # ten sam test na systemowym D3D9 i na DXVK z gry (kopia d3d9.dll obok programu)
    foreach ($n in 'tekstury', 'tekstury-dxvk', 'podmiana', 'podmiana-dxvk', 'ziarno', 'ziarno-dxvk') {
      New-Item -ItemType Directory -Force "$out\$n" | Out-Null
      $p = if ($n -like 'podmiana*') { 'texture_replace_test' } elseif ($n -like 'ziarno*') { 'film_grain_test' } else { 'texture_survey_test' }
      New-Cel $n "$t\$p.cpp" "$out\$n\$p.exe" @('/MT') @('d3d9.lib', 'user32.lib', '/link', '/MACHINE:X86') @("$out\dsf_enhanced.asi")
    }
    foreach ($n in 'tekstury-dxvk', 'podmiana-dxvk', 'ziarno-dxvk') { Copy-Item (Join-Path (Split-Path $gra) 'd3d9.dll') "$out\$n\d3d9.dll" -Force }
    New-Cel 'file_redirect' "$t\file_redirect_test.cpp" "$out\redirect\file_redirect_test.exe" @('/MT') @('/link', '/MACHINE:X86') @("$out\dsf_enhanced.asi")
  })
$zle = $cele | ForEach-Object -ThrottleLimit 6 -Parallel {
  $c = $_; $obj = "$using:out\obj-$($c.Nazwa)"; New-Item -ItemType Directory -Force $obj | Out-Null
  $opcje = $c.Opcje; $koniec = $c.Koniec
  $o = cl.exe /nologo /std:c++17 /EHsc /O2 /D_CRT_SECURE_NO_WARNINGS @opcje "/Fo:$obj\" "/Fe:$($c.Wynik)" $c.Plik @koniec 2>&1
  if ($LASTEXITCODE) { "KOMPILACJA $($c.Nazwa):`n" + ($o | Select-Object -Last 15 | Out-String) }
}
if ($zle) { $zle; throw 'Kompilacja nie powiodla sie.' }
$zle = $cele | Where-Object { $null -ne $_.Arg } | ForEach-Object -ThrottleLimit 6 -Parallel {
  $c = $_; $arg = $c.Arg; Set-Location (Split-Path $c.Wynik)
  $o = & $c.Wynik @arg 2>&1; $kod = $LASTEXITCODE
  Write-Host ('{0,-16} {1,-5} {2}' -f $c.Nazwa, $(if ($kod) { 'PADL' } else { 'ok' }), ($o | Select-Object -Last 1))
  if ($kod) { "TEST $($c.Nazwa):`n" + ($o | Select-Object -Last 15 | Out-String) }
}
if ($zle) { $zle; throw 'Testy nie przeszly.' }
Get-Item "$out\dsf_enhanced.asi" | ForEach-Object { "$($_.FullName)  $($_.Length) B" }

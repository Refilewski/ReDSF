# Builds the mod (x86) and its tests into mod\build with Visual Studio 18 and the Windows SDK (winget install Microsoft.WindowsSDK.10.0.26100).
# Leaves dsf-enhanced\build and dist alone (the author's build.ps1 deletes them). To install: install-postfx-test.ps1 -AsiOnly -Asi mod\build\dsf_enhanced.asi
param([switch]$NoTests)
$ErrorActionPreference = 'Stop'
$mod = Split-Path $PSScriptRoot; $src = "$mod\dsf-enhanced"; $out = "$mod\build"
$sdk = "${env:ProgramFiles(x86)}\Windows Kits\10"; $ver = '10.0.26100.0'
$vc = (Get-ChildItem "$env:ProgramFiles\Microsoft Visual Studio\*\*\VC\Tools\MSVC\*" -Directory | Sort-Object Name | Select-Object -Last 1).FullName
if (-not $vc) { throw 'No compiler from Visual Studio.' }
if (-not (Test-Path "$sdk\Include\$ver\um\windows.h")) { throw "No Windows SDK $ver in $sdk." }
New-Item -ItemType Directory -Force $out, "$out\redirect" | Out-Null
$env:INCLUDE = "$vc\include;" + (('ucrt', 'um', 'shared', 'winrt' | ForEach-Object { "$sdk\Include\$ver\$_" }) -join ';')
$env:LIB = "$vc\lib\x86;$sdk\Lib\$ver\ucrt\x86;$sdk\Lib\$ver\um\x86"
$env:PATH = "$vc\bin\Hostx64\x86;$vc\bin\Hostx64\x64;$env:PATH"
$t = "$src\tests"; $exe = Join-Path (Split-Path $mod) 'Driver San Francisco\Driver.exe'
function New-Target($name, $file, $out, $flags = @(), $last = @(), $arg = $null) { [pscustomobject]@{ Name = $name; File = $file; Out = $out; Flags = $flags; Last = $last; Arg = $arg } }
$targets = @(
  New-Target 'mod' "$src\src\dsf_enhanced.cpp" "$out\dsf_enhanced.asi" @('/MT', '/LD') @('user32.lib', 'd3d9.lib', 'dxguid.lib', '/link', '/MACHINE:X86', "/MAP:$out\dsf_enhanced.map")
  if (-not $NoTests) {
    New-Target 'cinematic_fit' "$t\cinematic_fit_test.cpp" "$out\cinematic_fit_test.exe" -arg @()
    New-Target 'fov_sites' "$t\fov_sites_test.cpp" "$out\fov_sites_test.exe" -arg @($exe)
    New-Target 'vs_jitter' "$t\vs_jitter_test.cpp" "$out\vs_jitter_test.exe" -last @('d3d9.lib', 'user32.lib') -arg @()
    New-Target 'postfx' "$t\postfx_test.cpp" "$out\postfx_test.exe" -arg @()
    New-Target 'window_parallax' "$t\window_parallax_test.cpp" "$out\window_parallax_test.exe" -last @('d3d9.lib', 'user32.lib') -arg @()
    New-Target 'menu' "$t\menu_test.cpp" "$out\menu_test.exe" -arg @("$out\menu_preview.bmp")
    # the same test on the D3D9 of the system and on the game's DXVK (a copy of d3d9.dll next to the program)
    foreach ($n in 'textures', 'textures-dxvk', 'replace', 'replace-dxvk', 'grain', 'grain-dxvk') {
      New-Item -ItemType Directory -Force "$out\$n" | Out-Null
      $p = if ($n -like 'replace*') { 'texture_replace_test' } elseif ($n -like 'grain*') { 'film_grain_test' } else { 'texture_survey_test' }
      New-Target $n "$t\$p.cpp" "$out\$n\$p.exe" @('/MT') @('d3d9.lib', 'user32.lib', '/link', '/MACHINE:X86') @("$out\dsf_enhanced.asi")
    }
    # DXVK of the game; when the mods are switched off it lies in the newest copy that holds it
    $dxvk = Get-Item "$(Split-Path $exe)\d3d9.dll", "$(Split-Path $exe)\_backup\*\previous\d3d9.dll" -ErrorAction SilentlyContinue | Select-Object -First 1
    if (-not $dxvk) { throw 'No d3d9.dll (DXVK) in the game or in its _backup.' }
    foreach ($n in 'textures-dxvk', 'replace-dxvk', 'grain-dxvk') { Copy-Item $dxvk "$out\$n\d3d9.dll" -Force }
    New-Target 'file_redirect' "$t\file_redirect_test.cpp" "$out\redirect\file_redirect_test.exe" @('/MT') @('/link', '/MACHINE:X86') @("$out\dsf_enhanced.asi")
  })
$bad = $targets | ForEach-Object -ThrottleLimit 6 -Parallel {
  $c = $_; $obj = "$using:out\obj-$($c.Name)"; New-Item -ItemType Directory -Force $obj | Out-Null
  $flags = $c.Flags; $last = $c.Last
  $o = cl.exe /nologo /std:c++17 /EHsc /O2 /D_CRT_SECURE_NO_WARNINGS @flags "/Fo:$obj\" "/Fe:$($c.Out)" $c.File @last 2>&1
  if ($LASTEXITCODE) { "COMPILING $($c.Name):`n" + ($o | Select-Object -Last 15 | Out-String) }
}
if ($bad) { $bad; throw 'Compiling failed.' }
$bad = $targets | Where-Object { $null -ne $_.Arg } | ForEach-Object -ThrottleLimit 6 -Parallel {
  $c = $_; $arg = $c.Arg; Set-Location (Split-Path $c.Out)
  $o = & $c.Out @arg 2>&1; $code = $LASTEXITCODE
  Write-Host ('{0,-16} {1,-7} {2}' -f $c.Name, $(if ($code) { 'FAILED' } else { 'ok' }), ($o | Select-Object -Last 1))
  if ($code) { "TEST $($c.Name):`n" + ($o | Select-Object -Last 15 | Out-String) }
}
if ($bad) { $bad; throw 'Tests failed.' }
Get-Item "$out\dsf_enhanced.asi" | ForEach-Object { "$($_.FullName)  $($_.Length) B" }

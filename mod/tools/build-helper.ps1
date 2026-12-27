# Builds the helper (x64: FSR and post-FX) and its tests into mod\build\helper, like build-mod.ps1.
# Leaves dsf-enhanced\dlss5\build alone. The headers of DLSS and FSR must already lie in dlss5\external (nothing is downloaded).
# Result: dsf-dlss5-helper.exe (without NR), applocal\dsf-dlss5-helper.exe (for opennr-test), dsf-dlss5-offscreen.exe, dsf-dlss5-client-test.exe (x86).
# To install: install-postfx-test.ps1 -HelpersOnly -Helper <...> -HelperNr <...applocal...>
$ErrorActionPreference = 'Stop'
$mod = Split-Path $PSScriptRoot; $src = "$mod\dsf-enhanced\dlss5"; $out = "$mod\build\helper"
$sdk = "${env:ProgramFiles(x86)}\Windows Kits\10"; $ver = '10.0.26100.0'; $ngx = "$src\external\dlss-sdk"; $ffx = "$src\external\fidelityfx"
$vc = (Get-ChildItem "$env:ProgramFiles\Microsoft Visual Studio\*\*\VC\Tools\MSVC\*" -Directory | Sort-Object Name | Select-Object -Last 1).FullName
$dxc = "$sdk\bin\$ver\x64\dxc.exe"
foreach ($p in "$vc\bin\Hostx64\x64\cl.exe", $dxc, "$(Split-Path $dxc)\dxil.dll", "$ngx\lib\nvsdk_ngx_s.lib", $ffx) { if (-not (Test-Path $p)) { throw "No $p" } }
New-Item -ItemType Directory -Force "$out\shaders", "$out\applocal" | Out-Null
$env:INCLUDE = "$vc\include;" + (('ucrt', 'um', 'shared', 'winrt' | ForEach-Object { "$sdk\Include\$ver\$_" }) -join ';')
$bad = Get-ChildItem "$src\shaders\*.hlsl" | ForEach-Object -ThrottleLimit 6 -Parallel {
  if ((Get-Content $_ -Raw) -notmatch 'void (\w+CS)\(') { "$($_.Name): no entry point"; return }
  $e = $Matches[1]; $o = & $using:dxc -T cs_6_6 -E $e -HV 2021 -O3 -WX -Qstrip_debug -Qstrip_reflect -Fh "$using:out\shaders\$e.h" -Vn "g_$e" $_.FullName 2>&1
  if ($LASTEXITCODE) { "SHADER $($_.Name):`n" + ($o | Select-Object -First 12 | Out-String) }
}
if ($bad) { $bad; throw 'The shaders did not compile.' }
$flags = @('/nologo', '/std:c++17', '/EHsc', '/O2', '/MT', '/W3', '/DUNICODE', '/D_UNICODE', '/DNOMINMAX', '/DWIN32_LEAN_AND_MEAN', '/D_CRT_SECURE_NO_WARNINGS', "/I$src\include", "/I$ngx\include", "/I$ffx", "/I$out\shaders")
$sources = 'nr_d3d12', 'sr_d3d12', 'fsr_d3d12', 'ngx_d3d12', 'ngx_trust', 'd3d12_util', 'postfx_d3d12', 'image_io', 'helper_main' | ForEach-Object { "$src\src\$_.cpp" }
$sources += "$src\tests\offscreen_test.cpp", "$src\tests\synthetic_scene.cpp"
New-Item -ItemType Directory -Force "$out\obj", "$out\obj86" | Out-Null
$bad = @($sources | ForEach-Object { [pscustomobject]@{ P = $_; A = 'x64'; O = 'obj' } }) + @("$src\tests\client_test.cpp", "$src\tests\synthetic_scene.cpp", "$src\src\image_io.cpp" | ForEach-Object { [pscustomobject]@{ P = $_; A = 'x86'; O = 'obj86' } }) |
  ForEach-Object -ThrottleLimit 6 -Parallel {
    $flags = $using:flags; $o = & "$using:vc\bin\Hostx64\$($_.A)\cl.exe" @flags /c "/Fo$using:out\$($_.O)\" $_.P 2>&1
    if ($LASTEXITCODE) { "COMPILING $($_.P):`n" + ($o | Select-String 'error' | Select-Object -First 8 | Out-String) }
  }
if ($bad) { $bad; throw 'Compiling failed.' }
$shared = 'nr_d3d12', 'sr_d3d12', 'fsr_d3d12', 'ngx_d3d12', 'ngx_trust', 'd3d12_util', 'postfx_d3d12' | ForEach-Object { "$out\obj\$_.obj" }
$libs = "$ngx\lib\nvsdk_ngx_s.lib", 'd3d12.lib', 'dxgi.lib', 'advapi32.lib', 'user32.lib', 'ole32.lib'
function Link-Exe($target, $arch, $flag, $files) {
  $env:LIB = "$vc\lib\$arch;$sdk\Lib\$ver\ucrt\$arch;$sdk\Lib\$ver\um\$arch"
  $o = & "$vc\bin\Hostx64\$arch\link.exe" /nologo "/MACHINE:$arch" /LARGEADDRESSAWARE "/DEPENDENTLOADFLAG:$flag" /SUBSYSTEM:CONSOLE "/OUT:$target" @files 2>&1
  if ($LASTEXITCODE) { $o | Select-Object -First 12; throw "Linking $target failed." }
}
Link-Exe "$out\dsf-dlss5-offscreen.exe" x64 0x800 (@("$out\obj\offscreen_test.obj", "$out\obj\synthetic_scene.obj", "$out\obj\image_io.obj") + $shared + $libs)
Link-Exe "$out\dsf-dlss5-helper.exe" x64 0x800 (@("$out\obj\helper_main.obj") + $shared + $libs)
Link-Exe "$out\applocal\dsf-dlss5-helper.exe" x64 0 (@("$out\obj\helper_main.obj") + $shared + $libs)
Link-Exe "$out\dsf-dlss5-client-test.exe" x86 0x800 @("$out\obj86\client_test.obj", "$out\obj86\synthetic_scene.obj", "$out\obj86\image_io.obj", 'd3d11.lib', 'dxgi.lib', 'user32.lib', 'ole32.lib')
Get-ChildItem $out -Recurse -Filter *.exe | ForEach-Object { "$($_.FullName)  $($_.Length) B" }

# Buduje DriverNGHook.asi (x86, Release) bez premake5, z plików i ustawień z premake5.lua projektu.
$ErrorActionPreference = 'Stop'
$work = Split-Path $PSScriptRoot
$src = Join-Path $work 'src\DriverNGToolkit-master\DriverNGToolkit-master'
if (-not (Test-Path $src)) { throw 'Brak mod\src\DriverNGToolkit-master: pobierz DriverNGToolkit jeszcze raz.' }
$dep = Join-Path $src 'src_dependency'
$out = Join-Path $work 'build\DriverNGHook'
$obj = Join-Path $out 'obj'
New-Item -ItemType Directory -Force $obj | Out-Null
$vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
$env:PATH = (Split-Path $vswhere) + ';' + $env:PATH
$vs = & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
$vcvars = Join-Path $vs 'VC\Auxiliary\Build\vcvars32.bat'
$common = '/nologo','/c','/O2','/Zi','/MT','/MP','/FS','/W1','/D_MBCS','/DNDEBUG','/DNOMINMAX','/D_CRT_SECURE_NO_WARNINGS','/D_CRT_SECURE_NO_DEPRECATE',
  '/wd4996','/wd4554','/wd4244','/wd4101','/wd4838','/wd4309',"/Fd`"$out\vc.pdb`""
$inc = "$src\DriverNGHook","$dep\HF\include","$dep\ImGui","$dep\ImGui\backends","$dep\lua\src","$dep\luafilesystem\src","$dep\imgui_lua" | ForEach-Object { "/I`"$_`"" }
function Compile($name, $flags, $files) {
  $d = Join-Path $obj $name; New-Item -ItemType Directory -Force $d | Out-Null
  $rsp = Join-Path $out "$name.rsp"
  Set-Content $rsp (($common + $flags + $inc + "/Fo`"$d\\`"" + ($files | ForEach-Object { "`"$_`"" })) -join "`r`n") -Encoding ascii
  cmd /d /c "call `"$vcvars`" >nul && cl @`"$rsp`""
  if ($LASTEXITCODE) { throw "Kompilacja $name nie powiodla sie ($LASTEXITCODE)" }
}
$im = "$dep\ImGui"
Compile 'imgui' @('/std:c++20','/EHsc') @("$im\imgui.cpp","$im\imgui_draw.cpp","$im\imgui_demo.cpp","$im\imgui_tables.cpp","$im\imgui_widgets.cpp","$im\backends\imgui_impl_dx9.cpp","$im\backends\imgui_impl_win32.cpp")
Compile 'imgui_lua' @('/std:c++20','/EHsc') @(Get-ChildItem "$dep\imgui_lua" -Recurse -Filter *.cpp | ForEach-Object FullName)
Compile 'c' @() (@(Get-ChildItem "$dep\luafilesystem\src" -Filter *.c | ForEach-Object FullName) + "$src\DriverLuaShim\DriverLuaShim.c")
Compile 'hook' @('/std:c++20','/EHsc') @(Get-ChildItem "$src\DriverNGHook" -Recurse -Filter *.cpp | ForEach-Object FullName)
$rsp = Join-Path $out 'link.rsp'
$objs = Get-ChildItem $obj -Recurse -Filter *.obj | ForEach-Object { "`"$($_.FullName)`"" }
Set-Content $rsp ((@('/nologo','/DLL','/MACHINE:X86','/DEBUG','/OPT:REF','/OPT:ICF',"/OUT:`"$out\DriverNGHook.asi`"",'d3d9.lib','dinput8.lib','dxguid.lib','user32.lib','gdi32.lib','shell32.lib','advapi32.lib','ole32.lib') + $objs) -join "`r`n") -Encoding ascii
cmd /d /c "call `"$vcvars`" >nul && link @`"$rsp`""
if ($LASTEXITCODE) { throw "Linkowanie nie powiodlo sie ($LASTEXITCODE)" }
Get-FileHash "$out\DriverNGHook.asi" | Format-List
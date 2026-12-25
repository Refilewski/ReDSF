$ErrorActionPreference = 'Stop'
$work = Split-Path (Split-Path $PSScriptRoot)
$d5 = "$work\dsf-enhanced\dlss5"
$out = "$work\build\ngx-probe"
$vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
$env:PATH = (Split-Path $vswhere) + ';' + $env:PATH
$vs = & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
$vcvars = Join-Path $vs 'VC\Auxiliary\Build\vcvarsall.bat'
$a = '/nologo','/std:c++17','/EHsc','/O2','/MT','/W3','/DUNICODE','/D_UNICODE','/DNOMINMAX','/DWIN32_LEAN_AND_MEAN','/D_CRT_SECURE_NO_WARNINGS',
  "/I`"$d5\include`"","/I`"$d5\external\dlss-sdk\include`"","`"$PSScriptRoot\ngx_probe.cpp`"","`"$d5\src\ngx_d3d12.cpp`"","`"$d5\src\d3d12_util.cpp`"",
  "`"$d5\external\dlss-sdk\lib\nvsdk_ngx_s.lib`"",'d3d12.lib','dxgi.lib','advapi32.lib','user32.lib','ole32.lib',"/Fo`"$out/`"","/Fe`"$out\ngx-probe.exe`""
Set-Content "$out\ngx-probe.rsp" ($a -join "`r`n") -Encoding ascii
cmd /d /c "call `"$vcvars`" x64 >nul && cl @`"$out\ngx-probe.rsp`" /link /MACHINE:X64 /DEPENDENTLOADFLAG:0x800"
exit $LASTEXITCODE

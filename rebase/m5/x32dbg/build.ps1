# Buduje wtyczke dsf_mcp.dp32 z mostek.cpp do folderu x32dbg i ustawia x32dbg tak, zeby nie przeszkadzal grze.
# x64dbg: github.com/x64dbg/x64dbg, rozpakowany do %USERPROFILE%\x64dbg (inne miejsce: zmienna X64DBG_DIR).
$ErrorActionPreference = 'Stop'
$dbg = if ($env:X64DBG_DIR) { $env:X64DBG_DIR } else { Join-Path $env:USERPROFILE 'x64dbg' }
$sdk = Join-Path $dbg 'pluginsdk'; $plugins = Join-Path $dbg 'release\x32\plugins'; $ini = Join-Path $dbg 'release\x32\x32dbg.ini'
$cc = Join-Path $env:ProgramFiles 'Windhawk\Compiler\bin\clang++.exe'
foreach ($p in $cc, "$sdk\_plugins.h") { if (-not (Test-Path $p)) { throw "Brak $p" } }
if (Get-Process x32dbg -ErrorAction SilentlyContinue) { throw 'Zamknij x32dbg: trzyma wtyczke i przy zamykaniu nadpisuje ustawienia.' }
New-Item -ItemType Directory -Force $plugins, "$sdk\dbghelp" | Out-Null
Set-Content "$sdk\dbghelp\dbghelp.h" '#include <dbghelp.h>' -Encoding ascii  # SDK szuka go w podfolderze, kompilator ma go bez
& $cc --target=i686-w64-windows-gnu -std=c++20 -O2 -Wall -Wno-unknown-pragmas -Wno-ignored-attributes -Wno-pessimizing-move -static -shared "-I$sdk" -o "$plugins\dsf_mcp.dp32" "$PSScriptRoot\mostek.cpp" "$sdk\x32bridge.lib" "$sdk\x32dbg.lib"
if ($LASTEXITCODE) { throw 'Kompilacja nie powiodla sie.' }

$ustaw = @(
  @('Engine', 'DetachOnExit', '1'),              # zamkniecie x32dbg odlacza, a nie zabija gre
  @('Engine', 'MaxSkipExceptionCount', '0'),     # bez limitu pominietych wyjatkow
  @('Exceptions', 'IgnoreRange', '80000003-80000003:first:nolog:debugger,00000000-00000000:second:nolog:debuggee'),  # staje na podlaczeniu, pauzie i nieobsluzonym wyjatku
  @('Gui', 'ReleaseNotesEpoch', 'FFFFFFFF'))     # okno powitalne blokowalo zamykanie
$l = [Collections.Generic.List[string]]@(if (Test-Path $ini) { [IO.File]::ReadAllLines($ini) })
foreach ($u in $ustaw) {
  $s = $l.IndexOf("[$($u[0])]"); if ($s -lt 0) { $l.Add("[$($u[0])]"); $s = $l.Count - 1 }
  for ($i = $s + 1; $i -lt $l.Count -and $l[$i] -notmatch '^\[' -and $l[$i] -notlike "$($u[1])=*"; $i++) {}
  if ($i -lt $l.Count -and $l[$i] -like "$($u[1])=*") { $l[$i] = "$($u[1])=$($u[2])" } else { $l.Insert($s + 1, "$($u[1])=$($u[2])") }
}
[IO.File]::WriteAllLines($ini, $l)
Write-Host "Gotowe: $plugins\dsf_mcp.dp32 i ustawienia w $ini"

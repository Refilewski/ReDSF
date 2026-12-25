# Serwer Ghidry dla MCP "ghidra" (bethington/ghidra-mcp 7.2.0, Apache-2.0), bez okna, na projekcie dsf. Tylko 127.0.0.1:8089.
#   .\serwer.ps1          start (kilka sekund); gdy juz dziala, tylko to mowi
#   .\serwer.ps1 -Stop    zapis zmian i koniec. Bez tego zostaje w pamieci i trzyma blokade projektu.
#   .\serwer.ps1 -Stop -BezZapisu    koniec i porzucenie zmian od ostatniego zapisu (gdy cos sie zepsulo w bazie)
param([switch]$Stop, [switch]$BezZapisu)
$ErrorActionPreference = 'Stop'
$baza = Join-Path $env:USERPROFILE 'ghidra'; $url = 'http://127.0.0.1:8089'; $log = "$env:APPDATA\ghidra\ghidra_12.2_PUBLIC\application.log"
function Get-Programy { try { (Invoke-RestMethod "$url/list_open_programs" -TimeoutSec 5 -NoProxy).programs } catch { $null } }
function Test-Port { [bool](Get-NetTCPConnection -LocalPort 8089 -State Listen -ErrorAction SilentlyContinue) }
if ($Stop) {
    if (-not (Test-Port)) { 'Serwer nie dziala.'; return }
    if ($BezZapisu) {
        $j = Get-Process -Id (Get-NetTCPConnection -LocalPort 8089 -State Listen).OwningProcess
        if ($j.ProcessName -notlike 'java*') { throw "Port 8089 trzyma $($j.ProcessName), a nie serwer Ghidry." }
        Stop-Process $j -Force -Confirm:$false; $j.WaitForExit(10000) | Out-Null
        Remove-Item "$baza\dsf\dsf.lock", "$baza\dsf\dsf.lock~" -ErrorAction SilentlyContinue
        'Serwer zatrzymany bez zapisu, projekt zwolniony.'; return
    }
    Invoke-RestMethod "$url/exit_ghidra" -Method Post -Body '{}' -ContentType 'application/json' -TimeoutSec 120 -NoProxy | ConvertTo-Json -Compress -Depth 5
    for ($i = 0; $i -lt 60 -and ((Test-Port) -or (Test-Path "$baza\dsf\dsf.lock")); $i++) { Start-Sleep -Milliseconds 500 }
    if (Test-Port) { throw 'Serwer nie zakonczyl sie w 30 s.' }
    'Serwer zatrzymany, projekt zwolniony.'; return
}
if (Test-Port) { if (Get-Programy) { 'Serwer juz dziala.'; return } else { throw 'Port 8089 jest zajety, ale nie ma tam otwartego Driver.exe.' } }
$start = (Get-ChildItem "$baza\ghidra_*\support\launch.bat" | Select-Object -Last 1).FullName
if (-not $start) { throw "Brak Ghidry w $baza" }
$env:GHIDRA_MCP_FILE_ROOT = $baza   # serwer nie siegnie do plikow poza tym folderem; skrypty Ghidry sa domyslnie wylaczone
# bez przekierowan: w Start-Process serwer trzymalby konsole wywolujacego, a znak > w poleceniu psuje launch.bat
$polecenie = "`"$start`" fg jdk GhidraMCP 4G `"`" com.xebyte.headless.GhidraMCPHeadlessServer --bind 127.0.0.1 --port 8089 --project `"$baza\dsf\dsf.gpr`" --program /Driver.exe"
$p = Start-Process cmd.exe "/d /c `"$polecenie`"" -WindowStyle Hidden -PassThru
for ($i = 0; $i -lt 120; $i++) {
    if (Get-Programy) { "Serwer dziala: Driver.exe z projektu dsf, $url. Koniec: serwer.ps1 -Stop"; return }
    if ($p.HasExited) { break }
    Start-Sleep -Milliseconds 500
}
Get-Content $log -Tail 8 -ErrorAction SilentlyContinue; throw 'Serwer nie otworzyl Driver.exe. Czy projekt nie jest otwarty w Ghidrze?'

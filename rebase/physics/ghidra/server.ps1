# The Ghidra server for the MCP "ghidra" (bethington/ghidra-mcp 7.2.0, Apache-2.0), no window, on the project dsf. Only 127.0.0.1:8089.
#   .\server.ps1          starts it (a few seconds); when it already works, only says so
#   .\server.ps1 -Stop    saves the changes and ends. Without this it stays in memory and keeps the project locked.
#   .\server.ps1 -Stop -Discard    ends and drops the changes since the last save (when something broke in the database)
param([switch]$Stop, [switch]$Discard)
$ErrorActionPreference = 'Stop'
$base = Join-Path $env:USERPROFILE 'ghidra'; $url = 'http://127.0.0.1:8089'; $log = "$env:APPDATA\ghidra\ghidra_12.2_PUBLIC\application.log"
function Get-Programs { try { (Invoke-RestMethod "$url/list_open_programs" -TimeoutSec 5 -NoProxy).programs } catch { $null } }
function Test-Port { [bool](Get-NetTCPConnection -LocalPort 8089 -State Listen -ErrorAction SilentlyContinue) }
if ($Stop) {
    if (-not (Test-Port)) { 'The server is not running.'; return }
    if ($Discard) {
        $j = Get-Process -Id (Get-NetTCPConnection -LocalPort 8089 -State Listen).OwningProcess
        if ($j.ProcessName -notlike 'java*') { throw "Port 8089 belongs to $($j.ProcessName), not to the Ghidra server." }
        Stop-Process $j -Force -Confirm:$false; $j.WaitForExit(10000) | Out-Null
        Remove-Item "$base\dsf\dsf.lock", "$base\dsf\dsf.lock~" -ErrorAction SilentlyContinue
        'The server was stopped without saving, the project is free.'; return
    }
    Invoke-RestMethod "$url/exit_ghidra" -Method Post -Body '{}' -ContentType 'application/json' -TimeoutSec 120 -NoProxy | ConvertTo-Json -Compress -Depth 5
    for ($i = 0; $i -lt 60 -and ((Test-Port) -or (Test-Path "$base\dsf\dsf.lock")); $i++) { Start-Sleep -Milliseconds 500 }
    if (Test-Port) { throw 'The server did not end in 30 s.' }
    'The server is stopped, the project is free.'; return
}
if (Test-Port) { if (Get-Programs) { 'The server already works.'; return } else { throw 'Port 8089 is taken, but no Driver.exe is open there.' } }
$start = (Get-ChildItem "$base\ghidra_*\support\launch.bat" | Select-Object -Last 1).FullName
if (-not $start) { throw "No Ghidra in $base" }
$env:GHIDRA_MCP_FILE_ROOT = $base   # the server cannot reach files outside this folder; scripts of Ghidra are off by default
# no redirection: in Start-Process the server would hold the console of the caller, and the character > breaks launch.bat
$line = "`"$start`" fg jdk GhidraMCP 4G `"`" com.xebyte.headless.GhidraMCPHeadlessServer --bind 127.0.0.1 --port 8089 --project `"$base\dsf\dsf.gpr`" --program /Driver.exe"
$p = Start-Process cmd.exe "/d /c `"$line`"" -WindowStyle Hidden -PassThru
for ($i = 0; $i -lt 120; $i++) {
    if (Get-Programs) { "The server works: Driver.exe from the project dsf, $url. The end: server.ps1 -Stop"; return }
    if ($p.HasExited) { break }
    Start-Sleep -Milliseconds 500
}
Get-Content $log -Tail 8 -ErrorAction SilentlyContinue; throw 'The server did not open Driver.exe. Is the project open in Ghidra?'

# Pseudo-C funkcji z Driver.exe do C:\Users\RefilPC\ghidra\dsf\c (poza projektem: to kod gry, nie publikować).
#   .\dekompiluj.ps1 0x8BD9B0 0x8C0DF0      (pierwszy raz: .\dekompiluj.ps1 -Import, trwa długo)
param([switch]$Import, [Parameter(ValueFromRemainingArguments)][string[]]$Adresy)
$ErrorActionPreference = 'Stop'
$baza = Join-Path $env:USERPROFILE 'ghidra'
$headless = (Get-ChildItem "$baza\ghidra_*\support\analyzeHeadless.bat" | Select-Object -Last 1).FullName
if (-not $headless) { throw "Brak Ghidry w $baza" }
$proj = "$baza\dsf"; New-Item -ItemType Directory -Force $proj | Out-Null
if (-not $env:GHIDRA_HEADLESS_MAXMEM) { $env:GHIDRA_HEADLESS_MAXMEM = '8G' }
if ($Import) {
    & $headless $proj dsf -import (Resolve-Path "$PSScriptRoot\..\..\..\Driver San Francisco\Driver.exe") -analysisTimeoutPerFile 3000 -max-cpu 8
} else {
    if (-not $Adresy) { throw 'Podaj adresy funkcji.' }
    & $headless $proj dsf -process Driver.exe -noanalysis -readOnly -scriptPath $PSScriptRoot -postScript Dekompiluj.java "$proj\c" @Adresy 2>&1 |
        Select-String 'Dekompiluj.java>|ERROR|Exception' | Tee-Object -Variable wynik
    if ("$wynik" -match 'LockException') { throw 'Projekt dsf jest otwarty: serwer MCP (zamknij: .\serwer.ps1 -Stop) albo okno Ghidry.' }
}
exit $LASTEXITCODE

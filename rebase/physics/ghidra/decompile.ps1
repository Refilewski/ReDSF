# Pseudo-C of functions of Driver.exe, written to %USERPROFILE%\ghidra\dsf\c (outside the project: this is the game's code, never publish it).
#   .\decompile.ps1 0x8BD9B0 0x8C0DF0      (the first time: .\decompile.ps1 -Import, takes long)
param([switch]$Import, [Parameter(ValueFromRemainingArguments)][string[]]$Addresses)
$ErrorActionPreference = 'Stop'
$base = Join-Path $env:USERPROFILE 'ghidra'
$headless = (Get-ChildItem "$base\ghidra_*\support\analyzeHeadless.bat" | Select-Object -Last 1).FullName
if (-not $headless) { throw "No Ghidra in $base" }
$proj = "$base\dsf"; New-Item -ItemType Directory -Force $proj | Out-Null
if (-not $env:GHIDRA_HEADLESS_MAXMEM) { $env:GHIDRA_HEADLESS_MAXMEM = '8G' }
if ($Import) {
    & $headless $proj dsf -import (Resolve-Path "$PSScriptRoot\..\..\..\Driver San Francisco\Driver.exe") -analysisTimeoutPerFile 3000 -max-cpu 8
} else {
    if (-not $Addresses) { throw 'Give the addresses of the functions.' }
    & $headless $proj dsf -process Driver.exe -noanalysis -readOnly -scriptPath $PSScriptRoot -postScript Decompile.java "$proj\c" @Adresy 2>&1 |
        Select-String 'Decompile.java>|ERROR|Exception' | Tee-Object -Variable result
    if ("$result" -match 'LockException') { throw 'The project dsf is open: the MCP server (close it: .\server.ps1 -Stop) or a window of Ghidra.' }
}
exit $LASTEXITCODE

# Runs Index.java on the project dsf, without a window. ../gamecode.py calls it.
#   .\index.ps1 import                                  once: a new project from the user's Driver.exe (takes long)
#   .\index.ps1 list C:\out\functions.tsv
#   .\index.ps1 fill C:\out\starts.txt parameters      the only one that changes the project
#   .\index.ps1 code C:\out\code.txt 6
# -Project: another folder with a project dsf in it (for a try on a copy)
param([Parameter(Mandatory, Position = 0)][ValidateSet('import', 'list', 'fill', 'code')][string]$What, [Parameter(ValueFromRemainingArguments)][string[]]$Rest, [string]$Project)
$ErrorActionPreference = 'Stop'
$base = Join-Path $env:USERPROFILE 'ghidra'; if (-not $Project) { $Project = "$base\dsf" }
$headless = (Get-ChildItem "$base\ghidra_*\support\analyzeHeadless.bat" | Select-Object -Last 1).FullName
if (-not $headless) { throw "No Ghidra in $base" }
$env:GHIDRA_HEADLESS_MAXMEM = '8G'
if ($What -eq 'import') {
    if (Test-Path "$Project\dsf.gpr") { throw "There is a project in $Project already." }
    New-Item -ItemType Directory -Force $Project | Out-Null
    & $headless $Project dsf -import (Resolve-Path "$PSScriptRoot\..\..\..\Driver San Francisco\Driver.exe") -analysisTimeoutPerFile 3000 -max-cpu 8; return
}
$mode = @(if ($What -ne 'fill') { '-readOnly' })
(Get-Process -Id $PID).PriorityClass = 'BelowNormal'   # what it starts inherits this: the game and the engine go first
& $headless $Project dsf -process Driver.exe -noanalysis @mode -max-cpu 8 -scriptPath $PSScriptRoot -postScript Index.java $What @Rest 2>&1 |
    Select-String 'Index.java>|ERROR|Exception|LockException' | ForEach-Object { $_.Line -replace '^\S+\s+Index\.java> ', '' -replace ' \(GhidraScript\)\s*$', '' } | Tee-Object -Variable result
if ("$result" -match 'LockException') { throw 'The project dsf is open: the MCP server (close it: .\server.ps1 -Stop) or a window of Ghidra.' }
if ("$result" -notmatch "DONE $What") { throw "Index.java $What did not finish." }

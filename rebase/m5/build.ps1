# Buduje bin\dsf_logger.dll i bin\attach.exe (x86), potem sprawdza je bez uruchamiania gry.
# Kompilator: clang z Windhawk, bo na dysku nie ma Windows SDK (tak samo jak w m3).
$ErrorActionPreference = 'Stop'
$here = $PSScriptRoot; $bin = Join-Path $here 'bin'; $obj = Join-Path $bin 'obj'
$cc = Join-Path $env:ProgramFiles 'Windhawk\Compiler\bin\clang++.exe'
if (-not (Test-Path $cc)) { throw "Brak kompilatora: $cc" }
$t = Join-Path $obj 'test\bin'; New-Item -ItemType Directory -Force $t | Out-Null
$flags = '--target=i686-w64-windows-gnu', '-std=c++20', '-O2', '-static', '-municode', '-fms-extensions', '-DUNICODE', '-D_UNICODE'
function Invoke-Cc { & $cc @flags @args; if ($LASTEXITCODE) { throw 'Kompilacja nie powiodla sie.' } }
Invoke-Cc -shared -o "$bin\dsf_logger.dll" "$here\src\logger.cpp" -luser32
Invoke-Cc -o "$bin\attach.exe" "$here\src\attach.cpp"
Invoke-Cc '-Wl,--image-base=0x20000000,--disable-dynamicbase' -o "$obj\test.exe" "$here\src\test.cpp"
# test w osobnym folderze: jego log nie miesza sie z prawdziwymi
Copy-Item (Join-Path $bin 'dsf_logger.dll') $t -Force
& (Join-Path $obj 'test.exe') (Join-Path (Split-Path (Split-Path $here)) 'Driver San Francisco\Driver.exe') (Join-Path $t 'dsf_logger.dll')
if ($LASTEXITCODE) { throw 'Test nie przeszedl.' }
# drugi raz: test udaje Driver.exe, a biblioteke podpina attach.exe
if (Get-Process Driver -ErrorAction SilentlyContinue) { Write-Host 'Gra dziala: pomijam test attach.exe.'; return }
$a = Join-Path $obj 'attach\bin'; New-Item -ItemType Directory -Force $a | Out-Null
Copy-Item "$bin\dsf_logger.dll", "$bin\attach.exe" $a -Force; Copy-Item "$obj\test.exe" "$a\Driver.exe" -Force
$exe = Join-Path (Split-Path (Split-Path $here)) 'Driver San Francisco\Driver.exe'
$g = Start-Process "$a\Driver.exe" "`"$exe`" `"$a\dsf_logger.dll`"" -WorkingDirectory $a -NoNewWindow -PassThru; $null = $g.Handle
Start-Sleep -Milliseconds 1500
& "$a\attach.exe" 5; $code = $LASTEXITCODE
if (-not $g.WaitForExit(40000)) { $g.Kill($true); throw 'Test attach.exe nie skonczyl sie.' }
if ($code -or $g.ExitCode) { throw "Test attach.exe nie przeszedl ($code, $($g.ExitCode))." }

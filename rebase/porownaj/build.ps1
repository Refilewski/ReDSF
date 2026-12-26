# Buduje bin\dsf_most.dll i bin\podepnij.exe (x86), potem sprawdza je bez gry: program udajacy Driver.exe z prawdziwym Lua gry.
# Kompilator: clang z Windhawk, jak w m5.
$ErrorActionPreference = 'Stop'
$here = $PSScriptRoot; $bin = Join-Path $here 'bin'; $t = Join-Path $bin 'obj\test'
$cc = Join-Path $env:ProgramFiles 'Windhawk\Compiler\bin\clang++.exe'
if (-not (Test-Path $cc)) { throw "Brak kompilatora: $cc" }
New-Item -ItemType Directory -Force $t | Out-Null
$flags = '--target=i686-w64-windows-gnu', '-std=c++20', '-O2', '-static', '-municode', '-fms-extensions', '-DUNICODE', '-D_UNICODE'
function Invoke-Cc { & $cc @flags @args; if ($LASTEXITCODE) { throw 'Kompilacja nie powiodla sie.' } }
Invoke-Cc -shared -o "$bin\dsf_most.dll" "$here\src\most.cpp"
Invoke-Cc -o "$bin\podepnij.exe" "$here\src\podepnij.cpp"
Invoke-Cc '-Wl,--image-base=0x20000000,--disable-dynamicbase' -o "$t\Driver.exe" "$here\src\test.cpp" -ld3d9
python "$here\sprawdz_most.py"
if ($LASTEXITCODE) { throw 'Test mostu nie przeszedl.' }
python "$here\sprawdz_mcp.py"
if ($LASTEXITCODE) { throw 'Test MCP nie przeszedl.' }

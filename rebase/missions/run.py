"""Runs the game's original scripts in lua32.exe on stand-ins for the engine (host.lua): python run.py [seconds] [drives|stands|wrong]

What it needs is made in the first run: out/lua32.exe, out/natives.tsv, out/bytecode/ and out/cars.tsv.
lua32.exe is 32-bit Lua 5.1.2 with float numbers, as the game's bytecode is written (source, MIT: ../lib/lua).
"""
import subprocess, sys

import scripts  # noqa: F401  (puts common on the path)
import natives
from cpp import build
from paths import REBASE

LUA = scripts.OUT / "lua32.exe"

if __name__ == "__main__":
    scripts.OUT.mkdir(exist_ok=True); scripts.unpack(); scripts.cars()
    if not natives.LIST.exists(): natives.main()
    if not LUA.exists(): build(LUA, *(f for f in (REBASE / "lib/lua/src").glob("*.c") if f.name not in ("luac.c", "print.c")), flags=("/w",))
    sys.exit(subprocess.run([LUA, "host.lua", *sys.argv[1:]], cwd=scripts.HERE, timeout=90).returncode)

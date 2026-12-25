"""Uruchamia oryginalne skrypty gry w lua32.exe na atrapach silnika (host.lua).

    sh build_lua.sh                 # raz
    python natives.py               # raz: out/natives.tsv
    python run.py [sekundy] [jedzie|stoi|zle]

Bajtkod trafia do out/bytecode/ (w .gitignore, to pliki gry).
"""

import subprocess
import sys

import scripts

OUT = scripts.HERE / "out"


def export():
    root = OUT / "bytecode"
    index = root / "index.tsv"
    if index.exists():
        return
    lines = []
    for p in scripts.packages():
        for i, (path, code) in enumerate(scripts.read_package(p)):
            (root / p).mkdir(parents=True, exist_ok=True)
            (root / p / f"{i:03}.luac").write_bytes(code)
            # źródło: "common\\\\gamelogic\\x.lua"; podwójny ukośnik oznacza korzeń paczki
            lines.append(f"{p}\t{path.split(chr(92) * 2, 1)[-1]}\t{i:03}")
    index.write_text("\n".join(lines) + "\n", encoding="latin-1", newline="\n")


if __name__ == "__main__":
    export()
    sys.exit(subprocess.run([OUT / "lua32.exe", "host.lua", *sys.argv[1:]], cwd=scripts.HERE, timeout=90).returncode)

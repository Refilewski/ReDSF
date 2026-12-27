"""Makes the file for a release on GitHub: python rebase/release.py -> rebase/engine/target/ReDSF-<version>-windows.zip

One exe with a note and the licences. The version is in engine/Cargo.toml. It stops when anything of the game or of this computer would get inside.
"""
import re, subprocess, sys, zipfile
from pathlib import Path

HERE = Path(__file__).resolve().parent; ENGINE = HERE / "engine"; EXE = ENGINE / "target/release/dsf.exe"
NOTE = """ReDSF {v} (ReDriver San Francisco)
A fan-made engine for the PC version of Driver: San Francisco (1.04). Not connected with Ubisoft.

You need your own copy of the game: none of it is in this file.
1. Put ReDSF.exe in a folder of its own, for example C:\\Games\\ReDSF. It keeps its settings there.
2. Start it. If it does not find the game, choose the folder with Driver.exe. ReDSF only reads it and changes nothing in it.
3. Enter: drive. Esc: menu (style, quality, cars, places, keys).
Another folder later: Esc, About, "Choose the folder of the game".

Needs Windows 10 or 11 (64-bit) and a graphics card with Vulkan 1.3 and a new driver. The Modern style also needs ray tracing.
Windows may warn that it does not know the program: it is not signed.
There are no missions, traffic or pedestrians yet.
"""


def main():
    subprocess.run(["pwsh", "-NoProfile", "-File", str(ENGINE / "build.ps1")], check=True); exe = EXE.read_bytes(); v = re.search(r'(?m)^version = "([\d.]+)"', (ENGINE / "Cargo.toml").read_text("utf8"))[1]
    for what in (Path.home().name.encode(), str(HERE.parents[1].name).encode()):
        if what in exe or what.decode().encode("utf-16-le") in exe: sys.exit(f"The program has a trace of this computer in it: {what.decode()}")
    if len(exe) > 20 << 20: sys.exit(f"The program is too large ({len(exe) >> 20} MB): are files of the game inside?")
    licences = "\n\n".join(f"{n}\nused for {w}\n\n{(HERE / 'lib' / d / 'LICENSE').read_text('utf8').strip()}" for n, w, d in (("driversf-forza, github.com/xob0t/driversf-forza", "reading the cars", "driversf-forza"), ("worldlod from dsf-enhanced, github.com/xob0t/dsf-enhanced", "reading the city", "worldlod")))
    out = ENGINE / f"target/ReDSF-{v}-windows.zip"
    with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z: z.write(EXE, "ReDSF.exe"); z.writestr("README.txt", NOTE.format(v=v).replace("\n", "\r\n")); z.writestr("LICENCES.txt", licences.replace("\r", "").replace("\n", "\r\n"))
    print(f"{out}\n{out.stat().st_size / 1e6:.1f} MB: {', '.join(i.filename for i in zipfile.ZipFile(out).infolist())}")


if __name__ == "__main__": main()

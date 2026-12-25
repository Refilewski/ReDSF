"""Reads the parts of Driver: San Francisco (PC) that the preview page needs from your own copy of the game
and writes them into one file, dsf-data.bin. The game folder is only read, never changed.

    python dsf-extract.pyz "C:\\Games\\Driver San Francisco"

Needs Python 3.11 or newer with numpy and Pillow, and about 500 MB of free space while it runs.
dsf-data.bin contains the game's models and textures: keep it to yourself, do not upload or share it.
"""

import contextlib
import gc
import importlib.util
import io
import json
import os
import runpy
import struct
import sys
import tempfile
import traceback
import zipfile
from pathlib import Path

CARS = ["62", "276", "197", "148", "171", "266"]
NEEDED = ["Install/dngvehicles.sp", "Install/san_francisco.dngc", "Locale/English/global.fchunk", "media/Fonts.fchunk", "media/GUI_SinglePlayer.fchunk", "media/ScriptsLuaScripts.fchunk",
          "media/SfxMisc.fchunk", "media/SfxParticles.fchunk"]
STEPS = [("cars", "m1/export_car.py", CARS), ("HUD and smoke", "m1/export_hud.py", []), ("city", "m2/export_city.py", []), ("collision", "m4/export_collision.py", [])]


def pack(viewer: Path, out: Path) -> int:
    """8 bytes "DSFDATA2", u32 length of the JSON list, the list {path: [offset, size]}, then the files."""
    files = sorted(p for d in ("cars", "city", "hud") for p in (viewer / d).rglob("*") if p.is_file())
    at, index = 0, {}
    for p in files:
        index[p.relative_to(viewer).as_posix()] = [at, p.stat().st_size]
        at += p.stat().st_size
    head = json.dumps(index).encode()
    with out.open("wb") as f:
        f.write(b"DSFDATA2" + struct.pack("<I", len(head)) + head)
        for p in files:
            f.write(p.read_bytes())
    return out.stat().st_size


def extract(game: Path, out: Path, work: Path, say=print) -> int:
    """All steps in this process: the page runs this same code in the browser (Pyodide), where no other process can be started.
    The exporters are separate programs with modules of the same name (common), so each one starts with a clean list of modules."""
    import numpy  # noqa: F401  (loaded once, before the list of modules is taken)
    from PIL import Image, ImageFile  # noqa: F401

    Image.preinit()
    for name in ("DSF_PARSER_DIR", "DSF_WORLD_PARSER_DIR", "DSF_MAP"):
        os.environ.pop(name, None)
    os.environ["DSF_GAME_DIR"] = str(game)
    argv, path, loaded = sys.argv, list(sys.path), set(sys.modules)
    for i, (what, script, args) in enumerate(STEPS, 1):
        say(f"[{i}/{len(STEPS)}] {what}...")
        sys.argv, sys.path[:0] = [script, *args], [str((work / script).parent)]
        try:
            with contextlib.redirect_stdout(io.TextIOWrapper(io.BytesIO(), encoding="utf-8")):
                runpy.run_path(str(work / script), run_name="__main__")
        finally:
            sys.argv, sys.path[:] = argv, path
            for name in set(sys.modules) - loaded:
                if str(work) in (getattr(sys.modules[name], "__file__", None) or ""):
                    del sys.modules[name]
            gc.collect()
    return pack(work / "m1" / "viewer", out)


def main() -> str | None:
    if sys.version_info < (3, 11):
        return "Python 3.11 or newer is needed."
    lacking = [n for n, m in (("numpy", "numpy"), ("Pillow", "PIL")) if not importlib.util.find_spec(m)]
    if lacking:
        return f"Missing: {', '.join(lacking)}. Install with:\n    {Path(sys.executable).name} -m pip install {' '.join(lacking)}"
    game = Path((sys.argv[1] if len(sys.argv) > 1 else input("Folder with Driver.exe: ")).strip().strip('"')).resolve()
    absent = [n for n in NEEDED if not (game / n).is_file()]
    if absent:
        return f"Not found in {game}:\n    " + "\n    ".join(absent)
    out = Path.cwd() / "dsf-data.bin"
    with tempfile.TemporaryDirectory(prefix="dsf-extract-") as tmp:
        with zipfile.ZipFile(sys.argv[0]) as z:
            z.extractall(tmp)
        try:
            size = extract(game, out, Path(tmp) / "remaster", lambda t: print(t, flush=True))
        except Exception:  # noqa: BLE001
            return f"This step failed. Please send this text back:\n{traceback.format_exc()[-3000:]}"
    print(f"Done: {out} ({size / 1e6:.0f} MB). Open it in the page. Please do not share this file.")
    return None


if __name__ == "__main__":
    error = main()
    if error:
        print(error)
    if len(sys.argv) < 2:
        input("Press Enter to close.")
    sys.exit(1 if error else 0)

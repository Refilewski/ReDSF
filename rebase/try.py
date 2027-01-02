"""Tries the game's logic without starting anything: no graphics card, no window, no sound (engine/src/blank.rs). Builds first and stops when that fails, so it never runs an old program.

    python rebase/try.py                 every script in compare/plays, and the lamps of sirens against lamps.json
    python rebase/try.py siren horn      only scripts with one of these words in the name
    python rebase/try.py --built siren   without building

A script: how it begins, then `second word`, and `second want NAME SIGN NUMBER` (engine/src/play.rs, names: Game::now). What the original does is measured once and written into the script."""
import os, subprocess, sys
from pathlib import Path

HERE = Path(__file__).resolve().parent; ENGINE = HERE / "engine"; words = [a for a in sys.argv[1:] if a != "--built"]
found = [p for p in sorted((HERE / "compare/plays").glob("*.play")) if not words or any(w in p.stem for w in words)]
if not found: sys.exit("no script has such a name")
if "--built" not in sys.argv:
    b = subprocess.run(["cargo", "build", "--release", "--bin", "ReDSF"], cwd=ENGINE, capture_output=True, text=True, encoding="utf-8")
    if b.returncode: sys.exit("not built, so nothing was tried:\n" + "\n".join([l for l in b.stderr.splitlines() if l.startswith("error") or "-->" in l][:20]))
r = subprocess.run([Path(os.environ.get("CARGO_TARGET_DIR", ENGINE / "target")) / "release" / ("ReDSF.exe" if sys.platform == "win32" else "ReDSF"), "--mods", "", "--try", *found], cwd=ENGINE, capture_output=True, text=True, encoding="utf-8"); wrong = r.returncode; print(r.stdout + r.stderr, end="", flush=True)  # a program with windows has no console of its own
if "good " not in r.stdout and not wrong: sys.exit("the program said nothing, so nothing was tried")
if not words or any("siren".startswith(w) or w in "lamps" for w in words): wrong |= subprocess.run([sys.executable, HERE / "compare/lamps.py"]).returncode
sys.exit(wrong)

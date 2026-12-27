"""Places of the game and of the format parsers. Import it with rebase/common on the path, before the parsers.

The parsers are copies in lib/ and are only imported: driversf-forza (https://github.com/xob0t/driversf-forza, MIT) for the cars
and worldlod from dsf-enhanced (https://github.com/xob0t/dsf-enhanced, MIT) for the city. The game's folder is only read.
If a backup of the original map exists it is used, because the one in Install/ may have been changed by a mod.
"""
import os, sys
from pathlib import Path

sys.dont_write_bytecode = True
REBASE = Path(__file__).resolve().parents[1]
ROOT = REBASE.parent
GAME = Path(os.environ.get("DSF_GAME_DIR", ROOT / "Driver San Francisco"))
EXE = GAME / "Driver.exe"
SAVES = Path.home() / "Documents/Ubisoft/Driver San Francisco"
ARCHIVE = GAME / "Install/dngvehicles.sp"
ORIGINAL = GAME / "_backup/oryginal-mapy/san_francisco.dngc"
MAP = Path(os.environ.get("DSF_MAP", ORIGINAL if ORIGINAL.exists() else GAME / "Install/san_francisco.dngc"))
os.environ["DSF_GAME_DIR"] = str(GAME)
for name, place in (("DSF_WORLD_PARSER_DIR", "worldlod"), ("DSF_PARSER_DIR", "driversf-forza")):
    sys.path.insert(0, os.environ.get(name, str(REBASE / "lib" / place / "src")))
if hasattr(sys.stdout, "reconfigure"): sys.stdout.reconfigure(encoding="utf-8")

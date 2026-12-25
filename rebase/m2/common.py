"""Paths shared by the scripts of milestone 2 (the city).

The format parser comes from worldlod in dsf-enhanced (https://github.com/xob0t/dsf-enhanced, MIT licence,
local copy in lib/). The game folder is opened read-only. If a backup of the original map exists it is
used, because the one in Install/ may have been changed by a mod.
"""

import os
import sys
from pathlib import Path

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
GAME = Path(os.environ.get("DSF_GAME_DIR", ROOT / "Driver San Francisco"))
ORIGINAL = GAME / "_backup/oryginal-mapy/san_francisco.dngc"
MAP = Path(os.environ.get("DSF_MAP", ORIGINAL if ORIGINAL.exists() else GAME / "Install/san_francisco.dngc"))
PARSER = Path(os.environ.get("DSF_WORLD_PARSER_DIR", HERE.parent / "lib/worldlod/src"))
sys.path.insert(0, str(PARSER))
sys.stdout.reconfigure(encoding="utf-8")

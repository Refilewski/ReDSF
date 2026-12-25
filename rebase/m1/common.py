"""Paths shared by the scripts of milestone 1.

The format parser comes from driversf-forza (https://github.com/xob0t/driversf-forza, MIT licence,
local copy in lib/) and is only imported here. The game folder is opened read-only.
"""

import os
import sys
from pathlib import Path

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
GAME = Path(os.environ.get("DSF_GAME_DIR", ROOT / "Driver San Francisco"))
ARCHIVE = GAME / "Install" / "dngvehicles.sp"
PARSER = Path(os.environ.get("DSF_PARSER_DIR", HERE.parent / "lib/driversf-forza/src"))
os.environ["DSF_GAME_DIR"] = str(GAME)
sys.path.insert(0, str(PARSER))
sys.stdout.reconfigure(encoding="utf-8")

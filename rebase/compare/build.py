"""Builds bin/dsf_bridge.dll and bin/attach.exe (32-bit), then tries them without the game: python build.py"""
import subprocess, sys
from pathlib import Path

HERE = Path(__file__).resolve().parent; sys.path.insert(0, str(HERE.parent / "common"))
from cpp import ABOVE_GAME, build_all

BIN, SRC = HERE / "bin", HERE / "src"
build_all(dict(out=BIN / "dsf_bridge.dll", files=[SRC / "bridge.cpp", "user32.lib"]), dict(out=BIN / "attach.exe", files=[SRC / "attach.cpp"]),
          dict(out=BIN / "obj/test/Driver.exe", files=[SRC / "test.cpp", "d3d9.lib", "user32.lib"], base=ABOVE_GAME))
for test in ("check_bridge.py", "check_mcp.py", "check_both.py"):
    if subprocess.run([sys.executable, HERE / test]).returncode: sys.exit(f"{test} failed.")

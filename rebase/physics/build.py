"""Builds bin/dsf_logger.dll and bin/attach.exe (32-bit), then tries them without the game: python build.py

In the first run the test loads the library itself, in the second it pretends to be Driver.exe and attach.exe puts the library in.
Each run has its own folder, so its recording does not mix with the real ones.
"""
import shutil, subprocess, sys, time
from pathlib import Path

HERE = Path(__file__).resolve().parent; sys.path.insert(0, str(HERE.parent / "common"))
import game
from cpp import ABOVE_GAME, build_all
from paths import EXE

BIN = HERE / "bin"; OBJ = BIN / "obj"; ALONE, ATTACHED = OBJ / "test/bin", OBJ / "attach/bin"
build_all(dict(out=BIN / "dsf_logger.dll", files=[HERE / "src/logger.cpp", "user32.lib"]), dict(out=BIN / "attach.exe", files=[HERE / "src/attach.cpp"]),
          dict(out=OBJ / "test.exe", files=[HERE / "src/test.cpp"], base=ABOVE_GAME))
for folder, files in ((ALONE, ("dsf_logger.dll",)), (ATTACHED, ("dsf_logger.dll", "attach.exe"))):
    folder.mkdir(parents=True, exist_ok=True)
    for f in files: shutil.copy(BIN / f, folder)
if subprocess.run([OBJ / "test.exe", EXE, ALONE / "dsf_logger.dll"]).returncode: sys.exit("The test failed.")
if game.running(): sys.exit("The game is running: attach.exe was not tested.")
shutil.copy(OBJ / "test.exe", ATTACHED / "Driver.exe")
fake = subprocess.Popen([ATTACHED / "Driver.exe", EXE, ATTACHED / "dsf_logger.dll"], cwd=ATTACHED); time.sleep(1.5)
code = subprocess.run([ATTACHED / "attach.exe", "5"]).returncode
try: fake.wait(40)
except subprocess.TimeoutExpired: fake.kill(); sys.exit("The test of attach.exe did not end.")
if code or fake.returncode: sys.exit(f"The test of attach.exe failed ({code}, {fake.returncode}).")
print("Built and tested.")

"""The original game straight into the last save: starts it, passes the first page and the menu ("Story") by itself. For playing, so with sound; the saves are copied first."""
import os

os.environ["DSF_SOUND"] = "1"  # before game.py starts anything
import bridge

try: print(bridge.enter(say=print)); print("The save is loaded. Have fun.")
except (bridge.Problem, ValueError) as e: raise SystemExit(str(e))

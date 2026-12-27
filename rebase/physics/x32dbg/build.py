"""Builds the plugin dsf_mcp.dp32 from bridge.cpp into the folder of x32dbg and sets x32dbg up so that it does not disturb the game.

x64dbg: github.com/x64dbg/x64dbg, unpacked to %USERPROFILE%/x64dbg (another place: the variable X64DBG_DIR).
"""
import os, sys
from pathlib import Path

HERE = Path(__file__).resolve().parent; sys.path.insert(0, str(HERE.parents[1] / "common"))
import game
from cpp import build

HOME = Path(os.environ.get("X64DBG_DIR") or Path.home() / "x64dbg"); SDK, X32 = HOME / "pluginsdk", HOME / "release/x32"
SETTINGS = (("Engine", "DetachOnExit", "1"),               # closing x32dbg detaches it and does not kill the game
            ("Engine", "MaxSkipExceptionCount", "0"),      # no limit of skipped exceptions
            ("Exceptions", "IgnoreRange", "80000003-80000003:first:nolog:debugger,00000000-00000000:second:nolog:debuggee"),  # stops when attaching, at a pause and at an exception nobody handles
            ("Gui", "ReleaseNotesEpoch", "FFFFFFFF"))      # the welcome window kept x32dbg from closing


def settings(lines):
    for section, name, value in SETTINGS:
        if f"[{section}]" not in lines: lines.append(f"[{section}]")
        at = i = lines.index(f"[{section}]") + 1
        while i < len(lines) and not lines[i].startswith("[") and not lines[i].startswith(name + "="): i += 1
        if i < len(lines) and lines[i].startswith(name + "="): lines[i] = f"{name}={value}"
        else: lines.insert(at, f"{name}={value}")
    return lines


if __name__ == "__main__":
    if not (SDK / "_plugins.h").exists(): sys.exit(f"No {SDK / '_plugins.h'}: unpack x64dbg there.")
    if game.processes("x32dbg.exe"): sys.exit("Close x32dbg: it holds the plugin and overwrites its settings when it closes.")
    (SDK / "dbghelp").mkdir(exist_ok=True); (SDK / "dbghelp/dbghelp.h").write_text("#include <dbghelp.h>\n")  # the SDK looks for it in a folder, the compiler has it without one
    build(X32 / "plugins/dsf_mcp.dp32", HERE / "bridge.cpp", SDK / "x32bridge.lib", SDK / "x32dbg.lib", "user32.lib", flags=(f"/I{SDK}", "/wd4996"))
    ini = X32 / "x32dbg.ini"; ini.write_text("\n".join(settings(ini.read_text("utf-8-sig").splitlines() if ini.exists() else [])) + "\n", "utf-8")
    print(f"Done: {X32 / 'plugins/dsf_mcp.dp32'} and the settings in {ini}")

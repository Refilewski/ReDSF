"""Packs the whole workshop for a friend who works on ReDSF too: more than the repository, less than the disk.

    python tools/pack.py            writes ../ReDSF-full-DATE.zip (beside the folder driver)
    python tools/pack.py --list     only shows what would go in, and how large it is
    python tools/pack.py --out X    another file

In: both repositories with their history and with what is not committed yet, all tools and MCP servers (Resolve too), the skills,
the built bridge and logger for the running game, recordings of drives, the findings not built in yet, Ghidra's MCP plugin, START-HERE.md.
Not in: the game and whatever is made from its files (scripts, database of the code, textures), films, build results, caches,
other people's libraries (engine/nr), settings of this computer. Every file is searched for keys and tokens first; one hit and nothing is written.
"""
import argparse, datetime, os, re, subprocess, sys, tempfile, zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]; ALL = ROOT.parent; GHIDRA = Path.home() / "ghidra/mcp/pobrane"
SECRET = re.compile(rb"api/webhooks/\d{15,}/[\w-]{30,}|\b[MNO][\w-]{23,27}\.[\w-]{6}\.[\w-]{27,}|\bgh[pousr]_[A-Za-z0-9]{30,}|github_pat_\w{30,}|\bsk-[\w-]{32,}|\bAKIA[A-Z0-9]{16}\b|-----BEGIN [A-Z ]*PRIVATE KEY-----")
# only for what git does not know: files in the repository always go in
NEVER = re.compile(r"(^|/)(Driver San Francisco|target|films|photos|hd|nr|__pycache__|node_modules|worktrees|obj)/|settings\.local\.json$|(^|/)\.env|\.(sp|dngc|fchunk|dds|car|astd|luac|pyc|pdb|rlib|mp4|mov|mkv|onnx)$|dsf-data\.bin$", re.I)
STORED = {".zip", ".png", ".jpg", ".jpeg", ".ogg", ".mp3", ".pack", ".webp"}  # packed already

START = r"""# ReDSF: the whole workshop

Packed on {date}. Unpack it to a short path without spaces in it.

| Folder | What |
|---|---|
| `driver` | the project: engine, tools, documents, history, also what is not committed yet. Rules for every AI: `driver/AGENTS.md`; the plan: `driver/docs/TODO.md` |
| `uni-ReDSF` | the importer for cars of other games |
| `driver-text-oarser` | scripts for the game's texts |
| `ReDSF-timmy3`, `ReDSF-timmy4` | findings that are not built in yet (`driver/docs/TODO.md`) |
| `ghidra-mcp` | the plugin for Ghidra and its Python part (bethington/ghidra-mcp 7.2.0, Apache-2.0) |

## 1. The game

PC version 1.04. Put its folder at `driver\Driver San Francisco`, so that `driver\Driver San Francisco\Driver.exe` is there, or set `DSF_GAME_DIR` to where it lies. It is only read. Copy your saves (`Documents\Ubisoft\Driver San Francisco`) before the first start.

## 2. The engine

Rust (rustup.rs), the Vulkan SDK (vulkan.lunarg.com), Visual Studio with C++ and the Windows SDK. Then:

    cd driver
    rebase\play.bat

The first build takes a while. DLSS, FSR and the neural denoisers need libraries of NVIDIA and AMD in `rebase\engine\nr`, which are not in here: `docs/SYSTEMS.md`. The engine runs without them.

## 3. Python and the MCP servers

Python 3.12, then in `driver`:

    python -m pip install -r rebase\requirements.txt
    python tools\dev.py

Open the folder `driver` in Claude Code: `.mcp.json` starts `dsf-code`, `dsf-physics`, `dsf-pair`, `dsf-film` and `dsf-resolve` by itself, the skills lie in `.claude/skills`. The mods of the game must be off for `dsf-pair`.

## 4. DaVinci Resolve

Install the free DaVinci Resolve. Server: `rebase/film/resolve_server.py`; how to work with it: `.claude/skills/davinci-resolve/SKILL.md`. Nothing has to be put into Resolve. Try it without Resolve: `python rebase\test.py film`.

## 5. What you make yourself from your own copy of the game

It is the game's code and data, so it is not in here:

    cd driver\rebase\missions
    python run.py 150 drives
    python luaread.py

makes the game's scripts as text. For `dsf-code` (who calls what in Driver.exe) unpack Ghidra 12.2 to `%USERPROFILE%\ghidra\ghidra_12.2_PUBLIC`, then:

    cd driver\rebase\code
    ghidra\index.ps1 import
    python gamecode.py build

The first one takes long. More: `docs/code.md`. The MCP `ghidra` itself is needed only to change that project: install the plugin (zip) from `ghidra-mcp` in Ghidra, then its Python part:

    python -m venv %USERPROFILE%\ghidra\mcp\env
    %USERPROFILE%\ghidra\mcp\env\Scripts\pip install ghidra-mcp\ghidra_mcp_bridge-7.2.0-py3-none-any.whl

## 6. Other people's notes (public, fetched by yourself)

Beside `driver`:

    git clone https://github.com/xob0t/DriverSFDecomp
    git clone https://github.com/xob0t/driversf-forza

## 7. Working together

`git pull` in `driver` works at once; to push you need to be invited to the repository. Files that were not committed when this was packed show up in `git status`: do not commit them, the owner will. Never commit game files or anything made from them. The licence of the engine: `rebase/LICENSE.md`.
"""


def git(folder, *a): return subprocess.run(["git", "-C", str(folder), *a], check=True, capture_output=True).stdout

def files(folder, keep=lambda rel: True):
    return [p for p in sorted(folder.rglob("*")) if p.is_file() and not p.is_symlink() and keep(p.relative_to(folder).as_posix())] if folder.exists() else []

def repository(folder, temp):
    """What git knows and what is new, and a clean copy of the history: no loose leftovers, no working trees, no settings."""
    names = lambda *a: [r for r in git(folder, "ls-files", "-z", *a).decode("utf8").split("\0") if r and (folder / r).is_file()]
    for rel in names() + [r for r in names("-o", "--exclude-standard") if not NEVER.search(r)]: yield folder / rel, f"{folder.name}/{rel}"
    copy = temp / folder.name; url = git(folder, "remote", "get-url", "origin").decode().strip()
    if "@" in url.split("//")[-1].split("/")[0]: sys.exit(f"The address of {folder.name} holds a name or a key: {folder.name} not packed, nothing written.")
    subprocess.run(["git", "clone", "-q", "--no-local", "--no-checkout", "--branch", git(folder, "branch", "--show-current").decode().strip(), str(folder), str(copy)], check=True)
    git(copy, "remote", "set-url", "origin", url); git(copy, "reset", "-q", "--mixed")
    for p in files(copy / ".git"): yield p, f"{folder.name}/.git/{p.relative_to(copy / '.git').as_posix()}"

def everything(temp):
    yield from repository(ROOT, temp)
    if (ALL / "uni-ReDSF/.git").exists(): yield from repository(ALL / "uni-ReDSF", temp)
    beside = [(ROOT / "rebase/physics/bin", None), (ROOT / "rebase/compare/bin", None), (ROOT / "rebase/physics/logs", None), (ROOT / "rebase/compare/out/both", None),
              (ALL / "driver-text-oarser", lambda r: r.endswith(".py") and "/" not in r),
              *((ALL / f"ReDSF-timmy{n}", lambda r: r.endswith((".md", ".rs", ".py", ".ps1", ".patch"))) for n in (3, 4))]
    for folder, keep in beside:
        for p in files(folder, keep or (lambda r: not NEVER.search(r))): yield p, p.relative_to(ALL).as_posix()
    for p in files(GHIDRA, lambda r: r.lower().startswith("ghidra") and r.endswith((".zip", ".whl"))): yield p, f"ghidra-mcp/{p.name}"

def main():
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter); today = datetime.date.today().isoformat()
    a.add_argument("--list", action="store_true"); a.add_argument("--out", type=Path, default=ALL / f"ReDSF-full-{today}.zip"); a = a.parse_args()
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as t:
        take = {name: p for p, name in everything(Path(t))}
        found = [name for name, p in take.items() if SECRET.search(p.read_bytes())]
        if found: sys.exit("A key or token seems to stand in these files, nothing written:\n  " + "\n  ".join(found))
        sizes = {}
        for name, p in take.items():
            key = "/".join(name.split("/")[:3 if name.startswith("driver/rebase") else 2]) if name.startswith("driver/") else name.split("/")[0]; n, s = sizes.get(key, (0, 0)); sizes[key] = (n + 1, s + p.stat().st_size)
        for key, (n, s) in sorted(sizes.items(), key=lambda x: -x[1][1])[:24]: print(f"{s / 1e6:8.1f} MB {n:6} files  {key}")
        print(f"{sum(s for _, s in sizes.values()) / 1e6:8.1f} MB {len(take):6} files  together, no keys found")
        if a.list: return
        part = a.out.with_suffix(".part")
        with zipfile.ZipFile(part, "w", zipfile.ZIP_DEFLATED, compresslevel=6) as z:
            z.writestr("START-HERE.md", START.replace("{date}", today))
            for name, p in take.items(): z.write(p, name, zipfile.ZIP_STORED if p.suffix.lower() in STORED else None)
        with zipfile.ZipFile(part) as z:
            if bad := z.testzip(): sys.exit(f"The zip is broken at {bad}: {part}")
        os.replace(part, a.out); print(f"{a.out}  {a.out.stat().st_size / 1e6:.0f} MB")

if __name__ == "__main__": main()

"""The workplace at a glance, for both projects. Reads only, changes nothing.

    python tools/dev.py            state: git, what is running, mods on or off, stale builds, last tests, next step
    python tools/dev.py check      links in the documents, syntax of the scripts, Polish left in the code, files that must not be in git
    python tools/dev.py space      what takes room on the disk and what of it can be made again

Exit code of check: 0 good, 1 something found.
"""
import ast, json, os, re, subprocess, sys, tempfile, time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]; REBASE = ROOT / "rebase"; GAME = ROOT / "Driver San Francisco"
sys.stdout.reconfigure(encoding="utf-8")
OTHERS = ("rebase/lib/", "mod/dsf-enhanced/")  # other people's code
MB = 1 << 20


def git(*a): return subprocess.run(["git", "-c", "core.quotepath=off", *a], cwd=ROOT, capture_output=True, text=True, encoding="utf-8").stdout
def files():
    """Everything that is or would be in the repository"""
    return [f for f in dict.fromkeys(git("ls-files", "-co", "--exclude-standard").splitlines()) if (ROOT / f).is_file()]
def ago(t):
    s = time.time() - t; return f"{s / 60:.0f} min ago" if s < 5400 else f"{s / 3600:.0f} h ago" if s < 129600 else f"{s / 86400:.0f} days ago"


# --- state

def processes():
    out = subprocess.run(["tasklist", "/fo", "csv", "/nh"], capture_output=True, text=True, errors="replace").stdout; return {l.split('","')[0].strip('"').lower() for l in out.splitlines()}


def stale():
    """Programs older than their sources"""
    pairs = [("engine", "engine/build.ps1", REBASE / "engine/target/release/ReDSF.exe", [REBASE / "engine/src"]), ("bridge", "compare/build.py", REBASE / "compare/bin/dsf_bridge.dll", [REBASE / "compare/src", REBASE / "common/inject.h"]),
             ("logger", "physics/build.py", REBASE / "physics/bin/dsf_logger.dll", [REBASE / "physics/src", REBASE / "common/inject.h"]), ("mod", "mod/tools/build-mod.ps1", ROOT / "mod/build/dsf_enhanced.asi", [ROOT / "mod/dsf-enhanced/src"])]
    for name, how, made, sources in pairs:
        if not made.exists(): yield f"{name}: not built ({how})"; continue
        newest = max((f.stat().st_mtime for s in sources for f in ([s] if s.is_file() else s.rglob("*")) if f.is_file()), default=0)
        if newest > made.stat().st_mtime: yield f"{name}: the sources are newer than the program ({how})"


def state():
    changed = git("status", "--porcelain", "-unormal").splitlines(); ahead = git("rev-list", "--count", "@{u}..HEAD").strip()
    print(f"git       {git('branch', '--show-current').strip()}, last commit {git('log', '-1', '--format=%h %s (%cr)').strip()}\n          {len(changed)} files not committed, {ahead or '?'} commits not pushed")
    on = processes(); print("running   " + (", ".join(n for n, p in (("game", "driver.exe"), ("our engine", "redsf.exe"), ("mod's helper", "dsf-dlss5-helper.exe")) if p in on) or "nothing of ours"))
    print("mods      " + ("no game in " + str(GAME) if not GAME.is_dir() else "on in the game" if (GAME / "winmm.dll").exists() else "off: the clean game (how to switch: mod/STATUS.md)"))
    old = list(stale()); print("builds    " + ("\n          ".join(old) if old else "all newer than their sources"))
    logs = sorted((Path(tempfile.gettempdir()) / "redsf-test").glob("*.log"))
    if logs:
        t = logs[-1].read_text("utf-8").split("\n\n=====")[0].splitlines(); bad = [l for l in t if re.search(r"\bFAILED\b", l)]; groups = dict.fromkeys(l.split()[0] for l in t[1:] if re.match(r"(rust|film|lua|code|compare|logger) ", l))
        print(f"tests     {', '.join(groups)}: " + ("; ".join(bad) if bad else "nothing failed") + f" ({ago(logs[-1].stat().st_mtime)})")
    else: print("tests     no log yet: python rebase/test.py")
    print("next      " + "\n          ".join(f"{where}: {t}" for where, t in steps()))


def steps():
    """The next step as the documents give it"""
    for f, pattern in (("rebase/engine/README.md", r"^## Next\n+(?:1\. )?(.+)"), ("mod/STATUS.md", r"^\*\*Next step:\*\* (.+)")):
        m = re.search(pattern, (ROOT / f).read_text("utf-8"), re.M)
        if m: t = m[1].replace("**", ""); yield f, t[:150] + ("..." if len(t) > 150 else "")


# --- check

def anchors(text): return {re.sub(r"[^\w\- ]", "", h.replace("`", "")).strip().lower().replace(" ", "-") for h in re.findall(r"^#+ (.+)$", text, re.M)}


def links(f, text):
    text = re.sub(r"```.*?```", "", text, flags=re.S)
    for m in re.finditer(r"\]\(([^)\s]+)\)|(?:src|href)=\"([^\"]+)\"", text):
        to = m[1] or m[2]
        if re.match(r"[a-z]+:", to): continue
        path, _, anchor = to.partition("#"); at = (ROOT / f).parent / path if path else ROOT / f
        if not at.exists(): yield f"{f}: no {to}"
        elif anchor and at.suffix == ".md" and anchor not in anchors(at.read_text("utf-8")): yield f"{f}: no heading {to}"


THEIRS = ("undo.ps1", "game/traffic_ai.py", "app/src/cpu/dsf_native_hooks.cpp")  # made while installing, or in other repositories


def names(f, text):
    """Paths of our files named in `...`: they get old when something is renamed"""
    for word in dict.fromkeys(re.findall(r"`([\w./\\-]*[\w-]\.(?:py|ps1|bat|sh|rs|cpp|java))(?: [^`]*)?`", re.sub(r"```.*?```", "", text, flags=re.S))):
        w = word.replace("\\", "/")
        if w not in THEIRS and "_backup/" not in w and not any((base / w).exists() for base in ((ROOT / f).parent, ROOT, REBASE, REBASE / "engine", ROOT / "mod", ROOT / "mod/dsf-enhanced", ROOT / "mod/dsf-enhanced/dlss5", REBASE / "engine/src", REBASE / "engine/src/shaders", REBASE / "lib/driversf-forza")) and not ("/" not in w and w in NAMES): yield f"{f}: names {word}, which is not there"


def script(f, text):
    try: tree = ast.parse(text)
    except SyntaxError as e: yield f"{f}:{e.lineno}: {e.msg}"; return
    modules = {a.asname or a.name.split(".")[0] for n in tree.body if isinstance(n, ast.Import) for a in n.names}
    for n in ast.walk(tree):  # a parameter called like a module hides it inside the function
        if isinstance(n, ast.FunctionDef):
            hidden = modules & {a.arg for a in n.args.args + n.args.kwonlyargs}; used = {x.value.id for x in ast.walk(n) if isinstance(x, ast.Attribute) and isinstance(x.value, ast.Name)}
            for h in hidden & used: yield f"{f}:{n.lineno}: the parameter {h} of {n.name} hides the module"


POLISH = re.compile(r"[ąćęłńóśźżĄĆĘŁŃÓŚŹŻ]|\b(?:nie|jest|oraz|tylko|przez|albo|jesli|zeby|wszystkie|plik[ui]?|brak|sprawdz\w*|bledy|dziala|zapisz\w*|wczytaj)\b", re.I)
CODE = (".py", ".rs", ".cpp", ".h", ".lua", ".ps1", ".bat", ".glsl", ".comp", ".vert", ".frag", ".java", ".inl", ".hlsl", ".toml", ".json")
MAY = ("tools/dev.py", "rebase/compare/check_bridge.py", "rebase/engine/src/json.rs", "rebase/physics/dsflog.py")  # on purpose: letters in tests, old recordings
ALLOWED = ("rebase/engine/third_party/SDL3/SDL3.dll",)  # the one binary of others that may be passed on: zlib licence beside it
DATA = re.compile(r"\.(?:sp|dngc|fchunk|dds|dll|exe|asi|onnx|luac|dsflog|raw)$|^Driver San Francisco/|snoopii", re.I)


def check():
    global NAMES; everything = files(); NAMES = {Path(f).name for f in everything}; found = []; count = {"documents": 0, "scripts": 0, "code": 0}
    for f in everything:
        size = (ROOT / f).stat().st_size
        if DATA.search(f) and not f.startswith(OTHERS) and f not in ALLOWED: found.append(f"{f}: data of the game or a binary, must not be in git")
        if size > 5 * MB: found.append(f"{f}: {size / MB:.0f} MB, too large for git")
        if f.startswith(OTHERS): continue
        if f.endswith(CODE + (".md",)): text = (ROOT / f).read_text("utf-8", "replace")
        if f.endswith(".md"): count["documents"] += 1; found += [*links(f, text), *names(f, text)]
        if f.endswith(".py"): count["scripts"] += 1; found += script(f, text)
        if f.endswith(CODE) and f not in MAY: count["code"] += 1; found += [f"{f}:{i}: Polish? {m[0]!r} in: {l.strip()[:90]}" for i, l in enumerate(text.splitlines(), 1) if (m := POLISH.search(l))]
    for l in found: print(l)
    try: servers = json.loads((ROOT / ".mcp.json").read_text("utf-8"))["mcpServers"]
    except ValueError as e: found.append(".mcp.json"); print(f".mcp.json: {e}"); servers = {}
    for n, s in servers.items():
        for a in s.get("args", []):
            if a.endswith((".py", ".mjs")) and not (ROOT / os.path.expandvars(a)).exists(): found.append(n); print(f".mcp.json: the server {n} needs {a}, which is not there")
    print(f"{', '.join(f'{k} {v}' for k, v in count.items())}, all files {len(everything)}: {len(found)} found" if found else f"Good: {', '.join(f'{v} {k}' for k, v in count.items())}, {len(everything)} files in the repository"); return bool(found)


# --- space

PLACES = [("rebase/engine/DriverSF.exe", "ReDSF.exe --pack"), ("rebase/engine/target", "engine/build.ps1"), ("rebase/engine/hd", "engine/hd.py, hours of the card"), ("rebase/engine/nr", "downloaded OpenNR"), ("rebase/engine/nr-0.7.1", "the OpenNR before 0.8.2"), ("rebase/engine/films", "drives and films of the user: cannot be made again"), ("rebase/engine/photos", "pictures of the user: cannot be made again"), ("rebase/physics/logs", "recorded drives: cannot be made again"), ("rebase/physics/bin", "physics/build.py"),
          ("rebase/missions/out", "missions/run.py"), ("rebase/compare/out", "working pictures"), ("mod/build", "mod/tools/build-mod.ps1"), ("mod/backups", "reports and old documents"), ("mod/opennr-test", "OpenNR, used by the game"), ("mod/dsf-enhanced/build", "do not delete"), ("mod/dsf-enhanced/dlss5", "do not delete"),
          ("Driver San Francisco/_backup", "copies of saves and files: do not delete"), ("Driver San Francisco/dsf_enhanced", "HD textures of the mod"), (".git", "")]


def size(p):
    if p.is_file(): return p.stat().st_size
    total = 0
    for folder, folders, names in os.walk(p): total += sum(os.lstat(os.path.join(folder, n)).st_size for n in names)
    return total


def space():
    for n, (p, how) in sorted(((size(ROOT / p), (p, how)) for p, how in PLACES if (ROOT / p).exists()), reverse=True): print(f"{n / MB:9.0f} MB  {p:<36} {how}")


if __name__ == "__main__":
    what = sys.argv[1] if len(sys.argv) > 1 else "state"
    if what not in ("state", "check", "space"): sys.exit(__doc__)
    sys.exit({"state": state, "check": check, "space": space}[what]() or 0)

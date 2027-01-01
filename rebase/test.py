"""All tests of rebase with one command, without starting the game.

    python rebase/test.py                     every group: rust, film, lua, code, compare, logger
    python rebase/test.py rust lua            chosen groups
    python rebase/test.py --changed           groups whose files changed since they last passed
    python rebase/test.py --save              remembers the numbers in test.json; later runs are compared with them

passed      the test judges its result itself, and it is good
measured    the test worked out numbers but has no limit: only the comparison with test.json tells whether they are good
left out    no data of the game or no recordings (or the game is running): nothing was checked
FAILED      an error, a bad result or a missing program

Exit code: 0 good, 1 something failed, 3 everything left out. Full output: %TEMP%/redsf-test/.
"""
import argparse, json, os, re, shutil, subprocess, sys, tempfile, time
from concurrent.futures import ThreadPoolExecutor
from dataclasses import dataclass, field
from datetime import datetime
from pathlib import Path
from typing import Callable

HERE = Path(__file__).resolve().parent; sys.path.insert(0, str(HERE / "common"))
import game
from paths import ARCHIVE, EXE, GAME, ROOT

SAVED = HERE / "test.json"
RESULTS = Path(tempfile.gettempdir()) / "redsf-test"
PASSED = RESULTS / "passed.json"  # {group: when it last passed}
LIMIT = 180  # seconds for a test
LESS, MORE, INFO = "less", "more", "info"  # what is better; INFO: a change matters, but it is not known whether it is good
SLACK = {"cost of a step [us]": 0.3}  # a measured time varies; all other numbers repeat to the last digit
FILES = {"rust": ("engine", "compare/plays", "compare/lamps.py", "compare/lamps.json", "try.py", "telemetry", "common", "lib"), "film": ("film", "common", "engine/src"), "lua": ("missions", "common", "lib/lua"), "compare": ("compare", "common", "engine/src/remote.rs", "engine/src/render.rs"), "logger": ("physics", "common"), "code": ("code", "common", "missions/luaread.py", "physics/dsflog.py")}
MADE = {"target", "bin", "out", "logs", "hd", "nr", "__pycache__", "images"}  # folders with results, not with sources


# --- numbers from the output of the tests: {name: (value, what is better)}

def by_pattern(*patterns):
    """A pattern with one group for each number. No match = no number"""
    return lambda t: {name: (float(m[1]), better) for name, pattern, better in patterns if (m := re.search(pattern, t, re.M))}


track = by_pattern(
    ("speed at rest [m/s]", r"^at rest: speed ([\d.]+)", LESS), ("0-50 km/h [s]", r"to 50/100/150 km/h ([\d.]+) s", INFO), ("0-100 km/h [s]", r"to 50/100/150 km/h [^,]+, ([\d.]+) s", INFO),
    ("top speed [km/h]", r"top ([\d.]+) km/h", INFO), ("braking from 60 mph [m]", r"^braking from 60 mph: ([\d.]+) m", INFO), ("handbrake with full lock, turned [deg]", r"^handbrake with full lock.*?turned (-?\d+)", INFO))
city = by_pattern(
    ("steps in a wall", r"with the middle of the car in a wall: (\d+)", LESS), ("steps in a solid", r"in a solid: (\d+)", LESS), ("returns from the void", r"returns from the void: (\d+)", LESS),
    ("on a roof", r"roof: (\d+)", LESS), ("stuck", r"stuck at an obstacle: (\d+)", LESS))
cost = by_pattern(("cost of a step [us]", r"^cost of a step of the player's car: ([\d.]+) us", LESS))
mission = by_pattern(
    ("files loaded", r"^files loaded:\s+(\d+)", MORE), ("engine functions used", r"^engine functions used:\s+(\d+)", INFO), ("empty stand-ins", r"empty stand-ins among them:\s+(\d+)", LESS), ("different errors", r"^different errors:\s+(\d+)", LESS))
turn = by_pattern(
    ("turn 1 s with throttle [deg/s]", r"^turn 1 s from 69 km/h, throttle 1:\s+(-?\d+)", INFO), ("turn 1 s without throttle [deg/s]", r"^turn 1 s from 69 km/h, throttle 0:\s+(-?\d+)", INFO),
    ("handbrake 0.6 s, turned [deg]", r"^handbrake 0\.6 s.*?turned\s+(-?\d+)", INFO), ("way out of a drift [s]", r"^drift on throttle.*?way out:\s+([\d.]+)", INFO))
STEP = ("balance", "dV side", "dV forward", "turning", "pitch", "roll", "tyre side front", "tyre side rear", "tyre along front", "tyre along rear", "spring front", "spring rear", "steering deg")


def turns(t): return {f"{car} {n}": x for car, block in re.findall(r"^== (\d+)(.*?)(?=^== |\Z)", t, re.M | re.S) for n, x in turn(block).items()}


def kerbs(t):
    out = {}
    for where, mm, count in re.findall(r"^(made up|city)\s+tries.*?height [\d.]+ / [\d.]+ / ([\d.]+) mm.*rocking: (\d+)", t, re.M):
        out |= {f"{where}: rocking": (float(count), LESS), f"{where}: largest swing [mm]": (float(mm), LESS)}
    return out


def recordings(t):
    """check game: step by step, stretches of 1.5 s, and the road under the wheels"""
    out, log = {}, None
    for line in t.splitlines():
        if m := re.match(r"(\S+)\s+samples ", line): log = m[1]
        elif log and (name := line[:22].strip()) in STEP and (m := re.match(r"\s*\d+\s+([\d.]+)\s+([\d.]+)", line[22:])):
            out |= {f"{log} {name}, {what}": (float(x), LESS) for what, x in zip(("median", "90%"), m.groups())}
    for log, what, *errors in re.findall(r"^(\S+)\s+(\S.*?)\s+n \d+ \|.*?error ([\d.]+) \| top slip.*?error ([\d.]+) \| speed error (-?[\d.]+)", t, re.M):
        out |= {f"{log} {what}, {name}": (abs(float(x)), LESS) for name, x in zip(("turn error [deg]", "slip error [deg]", "speed error [km/h]"), errors)}
    for log, lost, mm, kind in re.findall(r"^(\S+)\s+road under the wheels: \d+ points, missing (\d+); height: median [\d.]+ mm, 90% ([\d.]+).*?same surface ([\d.]+)%", t, re.M):
        out |= {f"{log} road, missing": (float(lost), LESS), f"{log} road, 90% [mm]": (float(mm), LESS), f"{log} same surface [%]": (float(kind), MORE)}
    return out


# --- list of the tests

@dataclass
class Test:
    group: str
    name: str
    folder: str
    command: list
    good: str | None = None  # a pattern that must be in the output; None: the test has no limit
    numbers: Callable | None = None
    data: list = field(default_factory=list)  # from the game or from recordings: missing = left out
    result: str = ""
    why: str = ""
    time: float = 0.0
    output: str = ""
    measured: dict = field(default_factory=dict)


RAMP = HERE / "code/out/calls/ramp.calls"  # made with the game: record.py play ramp car.step --runs 3 --out ramp
CALLS = HERE / "code/out/calls/wall.calls"  # made with the game: record.py play wall contact.solve contact.change contact.corner car.step --runs 2
def tests():
    logs = [HERE / f"physics/logs/{n}.dsflog" for n in re.findall(r"\d{8}-\d{6}", (HERE / "engine/src/bin/check.rs").read_text("utf-8"))]
    maps, scripts = [GAME / "Install/san_francisco.dngc", ARCHIVE], [GAME / "media/ScriptsLuaScripts.fchunk", ARCHIVE]
    py, check, dsf = sys.executable, *(str(HERE / f"engine/target/release/{n}.exe") for n in ("check", "ReDSF"))
    def rust(name, *args, **k): return Test("rust", name, "engine", [check, name, *args], data=k.pop("data", maps), **k)
    def picture(name, *style): return Test("rust", f"picture {name}", "engine", [dsf, "--shot", str(RESULTS / f"{name}.png"), "--frames", "120", "--gas", "1", *style], r"Vulkan errors: 0;", data=maps)
    return [
        Test("rust", "build", "engine", [shutil.which("pwsh") or "powershell", "-NoProfile", "-ExecutionPolicy", "Bypass", "-File", "build.ps1"], r"^\s*Finished"),
        rust("game", data=maps + logs, good=r"^Agrees with the recordings of the game", numbers=recordings), rust("track", "62", numbers=track), rust("city", "62", "1", numbers=city), rust("turn", "62", "171", numbers=turns),
        rust("kerb", "62", good=r"^made up .*rocking: 0$", numbers=kerbs), rust("cars", good=r"^cars: 150 of 150 drive"), rust("looks", good=r"^looks: written and read back the same"),
        rust("roads", good=r"^roads: cars and people get along"), rust("decks", good=r"^decks: \d+ places"), rust("pressure", good=r"^pressure: pressing is free"), rust("crowd", good=r"^50 sites 60s: \d+ people 0 pairs"), rust("ramp", good=r"^ramp: over it"), rust("sand", good=r"^0 failed"), rust("police", good=r"^police: they catch up"), rust("shift", good=r"^shift: the eye stays outside, cars change hands"), rust("sounds", good=r"^sounds: every situation is heard"), rust("legs", good=r"^legs: \d+ drivers, 0 with something outside"),
        Test("rust", "parts", "engine", ["cargo", "test", "--release", "--lib"], r"^test result: ok\. [1-9]"),
        Test("rust", "played without a card", "engine", [py, "../try.py", "--built"], r"^tried: [1-9]\d* scripts, 0 not as wanted[\s\S]*^lamps: .* 0 not as in the game", data=maps),
        Test("rust", "data", "engine", [py, "check_data.py"], r"^Agrees with the Python parsers", data=maps),
        Test("rust", "window", "engine", [py, "check_window.py"], r"^OK\s*\Z", data=maps),
        Test("rust", "dev menu", "engine", [py, "check_dev_menu.py"], r"^OK\s*\Z", data=maps),
        Test("rust", "play", "engine", [py, "check_play.py"], r"^OK\s*\Z", data=maps),
        Test("rust", "start and main menu of the original", "engine", [py, "check_intro.py"], r"^OK\s*\Z", data=maps),
        Test("rust", "telemetry", "engine", [py, "check_telemetry.py"], r"^OK\s*\Z", data=maps),
        Test("rust", "safe options", "engine", [py, "check_safe.py"], r"^OK\s*\Z", data=maps),
        Test("rust", "scripts of mods", "engine", [py, "check_script.py"], r"^OK\s*\Z", data=maps),
        Test("rust", "update", "engine", [py, "check_update.py"], r"^OK\s*\Z", data=maps),
        Test("rust", "telemetry server", "telemetry", [shutil.which("node") or "node", "check.mjs"], r"^OK\s*\Z"),
        picture("modern"), picture("original", "--style", "look=original"), picture("no-rays", "--style", "rays=0 film=2 mood=Fog"),
        Test("film", "MCP and recording", "film", [py, "check_mcp.py"], r"^OK\s*\Z", data=maps),
        Test("film", "DaVinci Resolve", "film", [py, "check_resolve.py"], r"^OK\s*\Z", data=[Path("C:/Program Files/Blackmagic Design/DaVinci Resolve/fuscript.exe")]),
        # "drives" last, so that out/used.tsv stays from the finished mission
        Test("lua", "mission 1: stands", "missions", [py, "run.py", "150", "stands"], r"^MISSION 1 NOT FINISHED", data=scripts), Test("lua", "mission 1: drives", "missions", [py, "run.py", "150", "drives"], r"^MISSION 1 FINISHED", mission, scripts),
        Test("lua", "the save", "missions", [py, "save.py", "--check"], r"^made-up save: OK\s*\Z"),
        Test("lua", "readable scripts", "missions", [py, "luaread.py", "--check"], r"the same bytecode \d+ \(99\.9 %\), not decompiled [01]\s*\Z", data=scripts),
        Test("code", "database, live, MCP", "code", [py, "check.py"], r"^OK\s*\Z"),
        Test("code", "a silent game", "common", [py, "check_mute.py"], r"^OK\s*\Z"),
        Test("code", "recorder", "code", [py, "check_record.py"], r"^OK\s*\Z", data=[EXE]),
        Test("code", "functions without the game", "code", [py, "check_alone.py"], r"^OK\s*\Z", data=[EXE]),
        Test("code", "backwards in time", "code", [py, "check_travel.py"], r"^OK\s*\Z", data=[EXE]),
        Test("code", "names with proof", "code", [py, "proof.py", "check"], r"^read \d+, seen \d+, tested [1-9]\d*\s*\Z"), Test("code", "tape", "code", [py, "check_tape.py"], r"^OK"), Test("code", "proof", "code", [py, "check_proof.py"], r"^proof tests passed"), Test("code", "who writes", "code", [py, "check_fieldwatch.py"], r"Wrong writer rejected"),
        Test("rust", "distances", "compare", [py, "distances.py"], r"^[1-9]\d*/\d+ plays measured, 0 worse, 0 changed, 0 errors$", data=maps + [HERE / "compare/out/both", HERE / "compare/distances.json"]),
        rust("leap", str(RAMP), "-2498.5", "38", "62", good=r"^[1-9]\d* starts, on the average", data=[RAMP, *maps]),
        rust("calls", str(CALLS), good=r"^contact\.solve: [1-9]\d* calls .* 0 further apart than 0\.1 %", data=[CALLS]),
        Test("compare", "bridge and MCP", "compare", [py, "build.py"], r"^OK\s*\Z", data=[EXE, *maps]),
        Test("compare", "list of a frame", "compare", [py, "check_draws.py"], r"^OK\s*\Z", data=[EXE]),
        Test("logger", "build", "physics", [py, "build.py"], r"^Built and tested\.", cost, [EXE]), Test("logger", "MCP", "physics", [py, "check_mcp.py"], r"^OK\s*\Z", data=[EXE]), Test("logger", "record", "physics", [py, "check_record.py"], r"^OK\s*\Z", data=[EXE]),
    ]


# --- running

def short(p): return p.relative_to(ROOT).as_posix() if p.is_relative_to(ROOT) else str(p)


def mistake(t, code):
    """One line: the message and the place"""
    m = re.search(r"^.*?((?:\w*(?:Error|Exception)\b|FAILED|No |\S.* failed).*)$", t, re.M); where = re.search(r"([\w-]+\.(?:py|lua|ps1|cpp|rs):\d+)", t)
    return (m[1].strip()[:110] if m else f"exit code {code}") + (f" ({where[1]})" if where else "")


def run(t):
    if lost := [p for p in t.data if not p.exists()]: t.result, t.why = "left out", f"no {short(lost[0])}" + (f" (+{len(lost) - 1})" if len(lost) > 1 else ""); return
    if not shutil.which(t.command[0]): t.result, t.why = "FAILED", f"no program {t.command[0]}"; return
    start = time.perf_counter(); env = {**os.environ, "PYTHONUTF8": "1", "PYTHONDONTWRITEBYTECODE": "1", "NO_COLOR": "1"}
    p = subprocess.Popen(t.command, cwd=HERE / t.folder, env=env, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    try: out, late = p.communicate(timeout=LIMIT)[0], False
    except subprocess.TimeoutExpired: subprocess.run(["taskkill", "/PID", str(p.pid), "/T", "/F"], capture_output=True); out, late = p.communicate()[0], True  # with the processes it has started
    t.time = time.perf_counter() - start; t.output = re.sub(r"\x1b\[[0-9;]*m", "", out.decode("utf-8", "replace")).replace("\r\n", "\n"); numbers = t.numbers(t.output) if t.numbers else {}
    if late: t.why = f"over {LIMIT} s"
    elif p.returncode: t.why = mistake(t.output, p.returncode)
    elif t.good and not re.search(t.good, t.output, re.M): t.why = "not the expected result"
    elif t.numbers and not numbers: t.why = "no numbers in the output"
    elif m := re.search(r"NaN(?!: 0\b)|Infinity", t.output): t.why = f"{m[0]} in the results"
    t.result = "FAILED" if t.why else "passed" if t.good else "measured"
    if not t.why: t.measured = numbers


def chain(found, need=None):
    """One after another; when the first one, a build, fails, the rest has nothing to test"""
    for i, t in enumerate(found):
        if i and need is None and found[0].result == "FAILED": t.result, t.why = "left out", f"{found[0].name} failed"
        else: run(t)


def run_all(groups):
    """The logger measures time, so its build goes first and alone. Then everything at once, but only one test at a time plays Driver.exe (compare and logger) and only one draws with the engine (2 GB of memory each)"""
    old = set((HERE / "physics/bin/obj").rglob("*.dsflog")); logger, rust, compare = groups["logger"], groups["rust"], groups["compare"]
    if (logger or compare) and game.running():  # the build replaces a library that the game may have loaded
        for t in logger + compare: t.result, t.why = "left out", "the game is running; close it and repeat"
        logger = compare = []
    chain(logger[:1])
    with ThreadPoolExecutor(max_workers=os.cpu_count() or 4) as pool:
        built = pool.submit(chain, rust[:1])
        def engine():
            built.result(); ok = rust and rust[0].result == "passed"; pictures = [t for t in rust[1:] if t.name.startswith(("picture", "window"))]
            if ok: return [pool.submit(chain, pictures + groups["film"], True), *(pool.submit(run, t) for t in rust[1:] if t not in pictures)]
            for t in rust[1:]: t.result, t.why = "left out", "the engine was not built"
            if not rust: return [pool.submit(chain, groups["film"], True)]
            for t in groups["film"]: t.result, t.why = "left out", "the engine was not built"
            return []
        def drivers():
            if logger and logger[0].result != "passed":
                for t in logger[1:]: t.result, t.why = "left out", "needs what build makes"
            else: chain(logger[1:], True)
            built.result(); chain(compare)
        jobs = [pool.submit(chain, groups["lua"], True), pool.submit(chain, groups["code"], True), pool.submit(drivers)]
        for j in engine() + jobs: j.result()
    if logger and logger[-1].result == "passed":  # made-up recordings of this run, about 30 MB
        for p in set((HERE / "physics/bin/obj").rglob("*.dsflog")) - old: p.unlink()


# --- what has changed

def newest(group):
    times = [0.0]
    for f in FILES[group]:
        for folder, folders, files in os.walk(HERE / f) if (HERE / f).is_dir() else [(HERE, [], [HERE / f])]:
            folders[:] = [d for d in folders if d not in MADE]; times += [os.path.getmtime(os.path.join(folder, x)) for x in files if not str(x).endswith(".md")]
    return max(times)


def read_json(p): return json.loads(p.read_text("utf-8")) if p.exists() else {}
def changed():
    """Groups with files newer than the last time they passed"""
    when = read_json(PASSED); return [g for g in FILES if newest(g) > when.get(g, 0)]


# --- comparison and saving

def compare(found, saved):
    """([(how, test, number, was, is)], how many are the same)"""
    changes, same = [], 0
    for t in found:
        old = saved.get(f"{t.group} {t.name}", {}).get("numbers", {})
        if not old or not t.measured: continue
        for n, was in old.items():
            if n not in t.measured: changes.append(("gone", t.name, n, was, None)); continue
            now, better = t.measured[n]
            if now == was or abs(now - was) <= SLACK.get(n, 0) * abs(was): same += 1
            else: changes.append(("different" if better == INFO else "better" if (now < was) == (better == LESS) else "worse", t.name, n, was, now))
        changes += [("new", t.name, n, None, x) for n, (x, _) in t.measured.items() if n not in old]
    order = ["worse", "gone", "different", "better", "new"]; return sorted(changes, key=lambda z: order.index(z[0])), same


def describe(found, saved, most=15):
    measured = [t for t in found if t.measured]; known = [t for t in measured if f"{t.group} {t.name}" in saved]
    if not known: return ["Nothing to compare with. To remember these numbers: python rebase/test.py --save"] if measured else []
    changes, same = compare(found, saved); days = sorted({saved[f"{t.group} {t.name}"]["saved"] for t in known}); count = {k: sum(z[0] == k for z in changes) for k in dict.fromkeys(z[0] for z in changes)}
    lines = [f"Against the numbers saved {' - '.join(dict.fromkeys((days[0], days[-1])))}: " + ", ".join([f"{k} {n}" for k, n in count.items()] + [f"unchanged {same}"])]
    for how, test, n, *pair in changes[:most]: lines.append("  {:<10} {}: {}  {} -> {}".format(how, test, n, *("-" if x is None else f"{x:g}" for x in pair)))
    if len(changes) > most: lines.append(f"  ... and {len(changes) - most} more, all are in the log")
    return lines


def save(found, saved):
    good = [t for t in found if t.measured]
    for t in good: saved[f"{t.group} {t.name}"] = {"saved": f"{datetime.now():%Y-%m-%d %H:%M}", "numbers": {n: x for n, (x, _) in t.measured.items()}}
    if good: SAVED.write_text(json.dumps(saved, ensure_ascii=False, indent=1) + "\n", encoding="utf-8", newline="\n")
    print(f"Saved the numbers of {len(good)} tests in {short(SAVED)}.")


def main():
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument("groups", nargs="*", metavar="group", help=", ".join(FILES)); a.add_argument("--changed", action="store_true", help="only groups changed since they last passed"); a.add_argument("--save", action="store_true", help="remember the numbers of this run")
    a = a.parse_args(); began, start = time.time(), time.perf_counter()
    if wrong := [g for g in a.groups if g not in FILES]: sys.exit(f"No group {', '.join(wrong)}. There are: {', '.join(FILES)}.")
    chosen = a.groups or (changed() if a.changed else list(FILES))
    if not chosen: print("Nothing has changed since the tests last passed."); return 0
    found = [t for t in tests() if t.group in chosen]; RESULTS.mkdir(exist_ok=True); run_all({g: [t for t in found if t.group == g] for g in FILES})
    for t in found:
        if not t.result: t.result, t.why = "FAILED", "was not run"  # never silently

    wide = max(len(t.name) for t in found) + 2; table = [f"{'group':<9}{'test':<{wide}}{'result':<10}{'time':>7}"]
    table += [f"{t.group:<9}{t.name:<{wide}}{t.result:<10}{f'{t.time:.1f} s' if t.time else '-':>7}  {t.why}".rstrip() for t in found]
    saved = read_json(SAVED); log = RESULTS / f"{datetime.now():%Y%m%d-%H%M%S}.log"
    log.write_text("\n".join(table + describe(found, saved, 10**6)) + "".join(f"\n\n===== {t.group} / {t.name}: {t.result} {t.why}\n{t.output}" for t in found), encoding="utf-8")
    for old in sorted(RESULTS.glob("*.log"))[:-20]: old.unlink()
    good = [g for g in chosen if all(t.result in ("passed", "measured") for t in found if t.group == g)]; PASSED.write_text(json.dumps({**read_json(PASSED), **dict.fromkeys(good, began)}))

    count = {r: sum(t.result == r for t in found) for r in ("passed", "measured", "left out", "FAILED")}
    print("\n".join(table)); print("\n" + ", ".join(f"{k} {n}" for k, n in count.items()) + f"; {time.perf_counter() - start:.0f} s in all"); print("\n".join(describe(found, saved)))
    if a.save: save(found, saved)
    print(f"Full log: {log}"); return 1 if count["FAILED"] else 3 if count["left out"] == len(found) else 0


if __name__ == "__main__": sys.exit(main())

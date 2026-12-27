"""MCP server for x32dbg: attaching to the game, breakpoints, memory, log.

It talks to the plugin dsf_mcp.dp32 (bridge.cpp, build.py) through a local pipe, without a network port.
Numbers in commands and expressions of x32dbg are hexadecimal. Test without the game: python test.py
"""
import contextlib, os, struct, subprocess, sys, threading, time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "common"))
import game
from stdio_mcp import BOOLEAN, INTEGER, STRING, Server, one_of, text

NAME = os.environ.get("DSF_PROCESS", "Driver")  # the test gives its own program: x32dbg remembers breakpoints by the name of the file
DBG = Path(os.environ.get("X64DBG_DIR") or Path.home() / "x64dbg") / "release/x32"
EXE, LOGS = DBG / "x32dbg.exe", DBG / "dsf-log" / NAME
PIPE = r"\\.\pipe\dsf-x32dbg"
server = Server("x32dbg")


class NoDebugger(ValueError): pass


def ask(q, limit=20):
    got = {}
    def work():
        try:
            for _ in range(100):  # the pipe takes one connection at a time
                try: f = open(PIPE, "r+b", buffering=0); break
                except FileNotFoundError: raise NoDebugger("x32dbg is not running, or it has no plugin dsf_mcp (build.py).")
                except OSError: time.sleep(.02)
            else: raise ValueError("the pipe of x32dbg is busy.")
            with f:
                b = q.encode(); f.write(struct.pack("<I", len(b)) + b)
                def read(n):
                    o = b""
                    while len(o) < n:
                        k = f.read(n - len(o))
                        if not k: raise ValueError("x32dbg broke off its answer.")
                        o += k
                    return o
                got["answer"] = read(struct.unpack("<I", read(4))[0]).decode("utf-8", "replace")
        except Exception as e: got["error"] = e
    t = threading.Thread(target=work, daemon=True); t.start(); t.join(limit)
    if t.is_alive(): raise ValueError(f"x32dbg has not answered for {limit} s.")
    if "error" in got: raise got["error"]
    if got["answer"][0] != "+": raise ValueError(got["answer"][1:])
    return got["answer"][1:]


def cmd(c): ask("cmd " + c)
def status(): return dict(l.split("=", 1) for l in ask("state").splitlines())
def runs(s): return s["running"] == "1"
def stands(s): return s["running"] == "0"
def number(a): return ask(f"eval {a}")
def bp_list(): return [l.split("\t") for l in ask("bp").splitlines()]  # address, kind, enabled, hits, name, condition, log
def wait(what, seconds):
    end = time.time() + seconds
    while time.time() < end:
        if what(status()): return True
        time.sleep(.1)
    return False
def attached():
    s = status()
    if s["attached"] != "1": raise ValueError("x32dbg is not attached to the game. Use the tool attach.")
    return s


def pause():
    """First through the enabled breakpoints: when one is hit all the time, the thread from DebugBreakProcess gets no chance"""
    found = [(x[0], "bpcond" if x[1] == "execute" else "bphwcond", x[5].removeprefix("condition ").replace('"', '\\"')) for x in bp_list() if x[2] == "enabled" and x[1] != "memory"]
    try:
        for a, k, _ in found: cmd(f'{k} {a}, "1"')
        if found and wait(stands, .5): return
    finally:
        for a, k, c in found: cmd(f'{k} {a}, "{c}"' if c else f"{k} {a}")
    if stands(status()): return
    ask("pause")
    if not wait(stands, 10): raise ValueError("the program did not stop in 10 s.")


@contextlib.contextmanager
def paused():
    """Breakpoints changed on the run can stay in the registers of a thread and crash the game after detaching"""
    was = runs(attached())
    if was: pause()
    try: yield
    finally:
        if was: cmd("run"); wait(runs, 5)


def code(at="eip", count=16): return "\n".join(l.rstrip("\t") for l in ask(f"dis {number(at)} {min(int(count), 500):x}").splitlines())
def describe():
    s = status()
    if s["attached"] != "1": return "x32dbg works but is not attached.\n" + ("\n".join(f"{NAME}.exe pid {p}, running for {age:.0f} s" for age, p in game.processes(NAME + ".exe")) or f"{NAME}.exe is not running.")
    o = f"attached to pid {s['pid']}, " + ("the program is running" if runs(s) else "the program is STOPPED")
    if stands(s): o += "\n" + " ".join(f"{k}={v}" for k, v in s.items() if k.startswith("e")) + "\n" + code("eip", 3)
    return o


ADDRESS = text("address from Ghidra (for example 0x8C0DF0) or an expression of x32dbg (for example [esp], ecx+C8); numbers are hexadecimal")


@server.tool("Is x32dbg attached and is the program running; when it is stopped, registers and the next instructions.")
def state(): return describe()


@server.tool("Starts x32dbg when needed and attaches it to the right (second) process Driver.exe. The game stops for a moment and goes on.", _read=False, pid=INTEGER, go_on=BOOLEAN)
def attach(pid=None, go_on=True):
    if pid is None:
        p = game.processes(NAME + ".exe")
        if not p: raise ValueError(f"{NAME}.exe is not running. The user starts the game.")
        age, pid = p[0]
        if age < game.FIRST: raise ValueError(f"{NAME}.exe (pid {pid}) has been running for only {age:.0f} s and may be the first process, which goes away soon. Try again in {game.FIRST - age:.0f} s.")
    try: s = status()
    except NoDebugger:
        if not EXE.exists(): raise ValueError(f"no {EXE}")
        subprocess.run(["explorer", EXE], stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL)  # through Explorer: x32dbg lives on when this session ends, otherwise it would take the game with it
        for _ in range(100):
            time.sleep(.2)
            try: s = status(); break
            except NoDebugger: pass
        else: raise ValueError("x32dbg did not start in 20 s, or did not load the plugin dsf_mcp.")
    if s["attached"] == "1":
        if int(s["pid"]) == int(pid): return "Already attached.\n" + describe()
        raise ValueError(f"x32dbg is attached to another process (pid {s['pid']}). First detach.")
    collect(); (LOGS / "all.log").write_bytes(b""); cmd(f"attach {int(pid):x}")
    if not wait(lambda s: s["attached"] == "1" and int(number("$pid"), 16) == int(pid), 20): raise ValueError("attaching did not work in 20 s. See the tool log.")
    if runs(status()): pause()
    old = ask("bp").strip(); old = "\nNOTE, x32dbg brought back breakpoints from the last session:\n" + old if old else ""
    if go_on:
        cmd("run")
        if not wait(runs, 5): return "Attached, but the program stands still.\n" + describe() + old
    return describe() + old


@server.tool("Removes the breakpoints and detaches x32dbg; the game goes on. Always before closing x32dbg.", _read=False)
def detach():
    s = attached(); remove("all")  # an INT3 left behind would crash the game
    if ask("bp").strip(): raise ValueError("some breakpoints could not be removed, so x32dbg stays attached.")
    if stands(s): cmd("run")
    time.sleep(.3)  # x32dbg may still have hits waiting in its queue
    if stands(status()): raise ValueError("the program has stopped again, so x32dbg stays attached.\n" + describe())
    cmd("detach")
    if not wait(lambda s: s["attached"] == "0", 10): raise ValueError("x32dbg is still attached.")
    return f"Detached from pid {s['pid']}, breakpoints removed, the program goes on."


KINDS = {"execute": None, "write": "w", "access": "r"}


@server.tool("Sets a breakpoint. The kind write = a hardware one, \"who writes here\" (at most 4 at a time). With log or stop=false it only records hits and does not stop the game, but every hit slows it down: avoid functions called thousands of times a second.",
             _read=False, address=ADDRESS, kind=one_of(*KINDS), size=one_of(1, 2, 4, kind="integer"), log=text("format of x32dbg, for example gas={f:ecx+C8} (a float at the address) or eax={eax}"), stop=BOOLEAN, condition=text("stop only then, for example ecx==12345678"))
def breakpoint(address, kind="execute", size=4, log=None, stop=None, condition=None):
    attached()
    if kind not in KINDS: raise ValueError(f"kind: {', '.join(KINDS)}")
    if size not in (1, 2, 4): raise ValueError("size: 1, 2 or 4")
    a = number(address); hardware = KINDS[kind]
    if hardware and int(a, 16) % size: raise ValueError(f"address {a} must be divisible by the size {size}.")
    if stop is None: stop = log is None and not condition
    if log is None and not stop and not condition:  # after a write EIP shows the next instruction, hence dis.prev
        value = f"float={{f:{a}}} hex={{x:[{a}]}}" if size == 4 else f"bytes={{mem;{size}@{a}}}"
        log = "{p:dis.prev(eip)} {i:dis.prev(eip)} | " + value if hardware else "ecx={p:ecx} | returns to {p:[esp]}"
    if '"' in (log or "") + str(condition or ""): raise ValueError('log and condition may not contain the character ". Use the tool command.')
    with paused():
        cmd(f"bphws {a}, {hardware}, {size}" if hardware else f"bp {a}")
        try:
            if log: cmd(f'{"bphwlog" if hardware else "bplog"} {a}, "[{a}] {log}"')
            if condition or not stop: cmd(f'{"bphwcond" if hardware else "bpcond"} {a}, "{condition or 0}"')
        except ValueError: remove(a); raise
    return next((l for l in ask("bp").splitlines() if l.startswith(a)), "The breakpoint did not appear in the list.")


@server.tool("List of the breakpoints with the number of hits.")
def breakpoints(): attached(); return ask("bp") or "No breakpoints."


@server.tool("Removes the breakpoint at an address, or \"all\".", _read=False, address=ADDRESS)
def remove(address):
    attached(); a = None if address == "all" else number(address); found = [x[:2] for x in bp_list() if a in (None, x[0])]
    if a and not found: raise ValueError(f"no breakpoint at {a}.")
    if found:
        with paused():
            for b, kind in found: cmd({"execute": "bc ", "memory": "bpmc "}.get(kind, "bphc ") + b)
    left = ask("bp"); return "Left:\n" + left if left.strip() else "No breakpoints are left."


@server.tool("Memory of the running game.", address=ADDRESS, size={**INTEGER, "description": "bytes, decimal; at most 65536"}, kind=one_of("hex", "float", "u32", "i32"))
def memory(address, size=64, kind="hex"):
    attached(); a = int(number(address), 16); b = bytes.fromhex(ask(f"mem {a:x} {size:x}"))
    if kind == "hex": return "\n".join(f"{a + i:08X}  {b[i:i + 16].hex(' '):<47}  {''.join(chr(c) if 32 <= c < 127 else '.' for c in b[i:i + 16])}" for i in range(0, len(b), 16))
    if kind not in ("float", "u32", "i32"): raise ValueError("kind: hex, float, u32 or i32")
    v = struct.unpack(f"<{len(b) // 4}{dict(float='f', u32='I', i32='i')[kind]}", b[:len(b) // 4 * 4])
    return "\n".join(f"{a + 4 * i:08X}  " + "  ".join(f"{x:g}" for x in v[i:i + 4]) if kind == "float" else f"{a + 4 * i:08X}  " + "  ".join(map(str, v[i:i + 4])) for i in range(0, len(v), 4))


@server.tool("Assembly from the memory of the game (with mods that changed the code).", address=ADDRESS, count=INTEGER)
def disasm(address="eip", count=16): attached(); return code(address, count)


@server.tool("The call stack of a stopped program.")
def callstack():
    if runs(attached()): raise ValueError("the program is running. The call stack is seen only when it is stopped.")
    return ask("stack") or "The call stack is empty."


MOVES = {"go": "run", "pause": "pause", "step": "sti", "step_over": "sto", "step_out": "rtr"}


@server.tool("go, pause, step, step_over, step_out. After a pause the registers come from a helper thread; those of the game are seen after a breakpoint is hit.", _read=False, action=one_of(*MOVES))
def control(action):
    if action not in MOVES: raise ValueError(f"action: {', '.join(MOVES)}")
    running = runs(attached())
    if (action == "pause") != running: return ("The program is already running." if running else "The program already stands.") if action in ("pause", "go") else "Stop the program first (pause)."
    if action == "pause": pause(); return describe()
    cmd(MOVES[action]); wait(lambda s: s["running"] == str(int(action == "go")) or s["attached"] == "0", 10); return describe()


def collect():
    """x32dbg keeps its log file for itself. So it gets a new file, and the earlier ones are then closed and can be read"""
    LOGS.mkdir(parents=True, exist_ok=True); new = LOGS / f"part-{time.time_ns()}.log"; ask(f"log {new}"); b = b""
    for _ in range(50):
        if new.exists(): break
        time.sleep(.05)
    else: raise ValueError("x32dbg did not open a new log file.")
    for f in sorted(LOGS.glob("part-*.log")):
        if f != new: b += f.read_bytes(); f.unlink()
    b = b"".join(l for l in b.splitlines(True) if not l.startswith((b"Log will be redirected", b"Log redirection is stopped")))
    with (LOGS / "all.log").open("ab") as h: h.write(b)
    return b


@server.tool("New lines of the x32dbg log, also from breakpoints that log.", contains=STRING, limit=INTEGER, from_start=BOOLEAN)
def log(contains="", limit=100, from_start=False):
    b = collect(); b = (LOGS / "all.log").read_bytes() if from_start else b
    l = [x for x in b.decode("utf-8-sig", "replace").splitlines() if x.strip() and contains.lower() in x.lower()]
    return (f"... {len(l) - limit} lines before\n" if len(l) > limit else "") + "\n".join(l[-limit:]) or "Nothing new in the log."


@server.tool("Any command of x32dbg, when a tool is missing. It can change the memory of the game.", _read=False, line=STRING)
def command(line): attached(); cmd(line); return "Done.\n" + describe()


if __name__ == "__main__": server.run()

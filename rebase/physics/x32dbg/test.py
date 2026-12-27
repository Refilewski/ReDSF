"""Test of the MCP server for x32dbg without the game, on the program target.cpp. About 60 s, opens the window of x32dbg for a moment."""
import ctypes, os, shutil, struct, subprocess, sys, tempfile, time
from pathlib import Path

os.environ["DSF_PROCESS"] = "dsf-target"
import mcp_server as m
import game
from cpp import AT_GAME, build
from stdio_mcp import Client

k32 = ctypes.WinDLL("kernel32"); k32.OpenProcess.restype = k32.OpenThread.restype = k32.CreateToolhelp32Snapshot.restype = ctypes.c_void_p; bad = 0


def ok(name, good, info=""):
    global bad; bad += not good
    print(("OK      " if good else "FAILED  ") + name + ("" if good else "\n" + str(info)), flush=True)
    if bad == 4: raise SystemExit("Too many mistakes, stopping.")


def debuggers(): return [pid for _, pid in game.processes("x32dbg.exe")]
def clean():
    for f in (m.DBG / "db").glob("dsf-target.exe.*"): f.unlink()
    shutil.rmtree(m.LOGS, ignore_errors=True)
def read(p, a, f="i"):
    """Memory read past x32dbg"""
    h = ctypes.c_void_p(k32.OpenProcess(0x10, False, p.pid)); b = ctypes.create_string_buffer(4)
    if not k32.ReadProcessMemory(h, ctypes.c_void_p(a), b, 4, None): raise OSError("ReadProcessMemory")
    k32.CloseHandle(h); return struct.unpack("<" + f, b.raw)[0]
class Thread(ctypes.Structure): _fields_ = [(x, ctypes.c_uint32) for x in ("size", "usage", "tid", "pid", "a", "b", "c")]
def traces(p, code):
    """After detaching: registers DR7 of threads that are not zero, and changed bytes of code"""
    o = [f"code {a:X}" for a, b in code.items() if read(p, a) != b]; s = ctypes.c_void_p(k32.CreateToolhelp32Snapshot(4, 0)); w = Thread(size=28); more = k32.Thread32First(s, ctypes.byref(w)); n = 0
    while more:
        if w.pid == p.pid:
            h = ctypes.c_void_p(k32.OpenThread(0x4A, False, w.tid)); c = (ctypes.c_uint32 * 179)(0x10010)  # WOW64_CONTEXT, only the debug registers
            k32.Wow64SuspendThread(h)
            if k32.Wow64GetThreadContext(h, c): n += 1; o += [f"thread {w.tid} DR7={c[6]:X}"] if c[6] & 0xFF else []
            k32.ResumeThread(h); k32.CloseHandle(h)
        more = k32.Thread32Next(s, ctypes.byref(w))
    k32.CloseHandle(s); return o if n >= 4 else o + [f"only {n} threads could be read"]
def goes(p, a): x = read(p, a); time.sleep(.6); return read(p, a) > x


if debuggers(): sys.exit("x32dbg is open. Close it before the test.")
with tempfile.TemporaryDirectory(prefix="dsf-x32dbg-", ignore_cleanup_errors=True) as tmp:
    exe = Path(tmp) / "dsf-target.exe"; clean(); p = None; build(exe, Path(m.__file__).with_name("target.cpp"), "user32.lib", base=AT_GAME)
    with Client(m.__file__) as c:
        n = c.tool
        try:
            ok("list of the tools", len(c.tools) == 12, c.tools)
            t, e = n("state"); ok("state without x32dbg is a clear message", e and "not running" in t, t)
            t, e = n("attach"); ok("attaching without the game is refused", e and "not running" in t, t)
            p = subprocess.Popen([exe], stdout=subprocess.PIPE); start = time.time(); step, counter, speed, exceptions, busy = (int(x, 16) for x in p.stdout.readline().split()); A = f"{step:08X}"; code = {a: read(p, a) for a in (step, busy)}
            t, e = n("attach"); ok("a fresh process is refused", e and "first process" in t, t)
            t, e = n("attach", pid=p.pid); ok("attached, the program goes on", not e and "program is running" in t and goes(p, counter), t)
            t, e = n("disasm", address=A, count=4); ok("assembly at the address as it is", not e and t.startswith(A) and "mov" in t, t)
            t, e = n("memory", address=hex(speed), size=4, kind="float"); ok("memory as a float", not e and abs(float(t.split()[1]) - read(p, speed, "f")) < 5, t)
            t, e = n("breakpoint", address=hex(step), log="n={d:[esp+4]}"); ok("a breakpoint that logs", not e and A in t, t)
            t, e = n("breakpoint", address=hex(speed), kind="write", stop=False); ok("a hardware one on writing", not e and "write" in t, t)
            w = read(p, exceptions); went = goes(p, counter); time.sleep(2); t, _ = n("log", limit=400)
            a = [l for l in t.splitlines() if f"[{A}] n=" in l]; z = [l for l in t.splitlines() if f"[{speed:08X}]" in l]
            ok("a log without stopping", went and len(a) > 10 and int(a[-1].split("n=")[1]) > int(a[0].split("n=")[1]), t[-600:])
            ok("it is seen who writes", len(z) > 10 and any(s in z[-1] for s in ("movss", "fstp", "mov")) and step <= int(z[-1].split("] ")[1].split()[0], 16) < step + 0x40 and "float=" in z[-1], z[-3:] or t[-600:])
            print("        for example: " + (z[-1] if z else "-"))
            t, _ = n("state"); ok("exceptions of the program do not stop it", read(p, exceptions) > w and "program is running" in t, t)
            t, e = n("breakpoint", address=hex(counter), kind="write", size=3); ok("a bad size is refused", e, t)
            t, e = n("breakpoint", address=hex(counter + 1), kind="write"); ok("an uneven address is refused", e, t)
            t, e = n("remove", address="all"); ok("removing all", not e and "No breakpoints are left" in t, t)
            at = read(p, counter) + 20; n("breakpoint", address=hex(step), condition=f"[esp+4]=={at:x}"); time.sleep(2.5)
            t, _ = n("state"); ok("a condition stops at the right step", "STOPPED" in t and f"eip={A}" in t and read(p, counter) == at - 1, t)
            t, e = n("callstack"); ok("call stack", not e and "to " in t, t)
            t, e = n("control", action="step"); ok("step", not e and "STOPPED" in t and f"eip={A}" not in t, t)
            t, e = n("control", action="go"); ok("go", not e and goes(p, counter), t)
            t, e = n("control", action="pause"); ok("pause", not e and "STOPPED" in t and not goes(p, counter), t)
            n("breakpoint", address=hex(step)); t, e = n("detach"); ok("detaching from a pause and with a breakpoint", not e, t)
            ok("the program lives after detaching", p.poll() is None and goes(p, counter)); s = traces(p, code); ok("no traces of breakpoints", not s, s)
            time.sleep(max(0, game.FIRST + 2 - (time.time() - start)))
            t, e = n("attach"); ok("attaching again without a pid", not e and f"pid {p.pid}" in t and goes(p, counter), t)
            t, e = n("detach"); ok("detaching for the second time", not e and goes(p, counter), t)
            wrong = ""
            for i in range(8):  # a thread hits a breakpoint all the time: this is where an INT3 left at detaching shows up
                for tool, args in (("attach", {"pid": p.pid}), ("breakpoint", {"address": hex(busy), "stop": False}), ("breakpoint", {"address": hex(speed), "kind": "write", "stop": False}), ("detach", {})):
                    t, e = n(tool, **args); time.sleep(.15)
                    if e or p.poll() is not None: wrong = f"try {i + 1}, {tool}: {t}, code of the program {p.poll()}"; break
                wrong = wrong or ", ".join(traces(p, code))
                if wrong: break
            ok("8 times detached under load", not wrong and goes(p, counter), wrong)
            t, e = n("attach", pid=p.pid); n("breakpoint", address=hex(busy), stop=False); time.sleep(1); t, _ = n("breakpoints"); print("        hits in about 1 s: " + t.split("hits ")[1].split("\t")[0])
            for d in debuggers(): subprocess.run(["taskkill", "/PID", str(d)], capture_output=True)  # an ordinary closing of the window
            time.sleep(3); ok("closing x32dbg does not kill the program", not e and not debuggers() and p.poll() is None and goes(p, counter), f"x32dbg {debuggers()}, code of the program {p.poll()}, counter {read(p, counter)}, exceptions {read(p, exceptions)}, after {time.time() - start:.0f} s, {traces(p, code)}")
            t, e = n("attach", pid=p.pid); ok("a note about breakpoints brought back", not e and "brought back" in t and f"{busy:08X}" in t, t)
            t, e = n("detach"); s = traces(p, code); ok("the last detaching", not e and not s and goes(p, counter), (t, s))
        finally:
            for d in debuggers(): subprocess.run(["taskkill", "/F", "/PID", str(d)], capture_output=True)  # there was none before the test, so this one is ours
            if p and p.poll() is None: p.kill(); p.wait()
    time.sleep(.5); clean()
print("Everything passed." if not bad else f"Failed: {bad}"); sys.exit(bool(bad))

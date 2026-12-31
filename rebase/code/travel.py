"""Time Travel Debugging (Microsoft, free): every instruction of a program is written down, and afterwards one can ask who wrote a value, backwards in time too.

  python travel.py function COPY [NUMBER]      one call of a function from a copy of the game's memory (alone.py copy), without the game: a second, exact, all of it to be read
  python travel.py game NAME [SECONDS]         the running game for so many seconds (2). It nearly stands still meanwhile, and the file is large
  python travel.py wrote NAME ADDRESS [SIZE]   which instructions wrote these bytes (4), with values: this+0x17c for a recording of a function
  python travel.py ran NAME FUNCTION           when a function of Driver.exe was called

Recording needs administrator rights: Windows asks the user each time, nobody else can say yes. Asking needs none. Recordings lie in out/travel: they hold the game's memory, never publish them.
Install once: winget install Microsoft.TimeTravelDebugging Microsoft.WinDbg; the user accepts Microsoft's licence at the first start of ttd.exe. By hand: WinDbg opens the .run file.
"""
import base64, os, re, subprocess, sys, time
from pathlib import Path
HERE = Path(__file__).resolve().parent
for p in (HERE, HERE.parent / "common"):
    if str(p) not in sys.path: sys.path.insert(0, str(p))
OUT = HERE / "out/travel"; APPS = Path(os.environ.get("LOCALAPPDATA", "")) / "Microsoft/WindowsApps"; TTD, CDB = APPS / "ttd.exe", APPS / "cdbX64.exe"


def rights(command):
    """Runs a PowerShell command with administrator rights. The user has to say yes in the window of Windows"""
    code = base64.b64encode(command.encode("utf-16-le")).decode()
    r = subprocess.run(["powershell", "-NoProfile", "-Command", f"Start-Process powershell -Verb RunAs -WindowStyle Hidden -ArgumentList '-NoProfile','-EncodedCommand','{code}'"], capture_output=True, text=True)
    if r.returncode: raise ValueError("Windows asked for administrator rights and nobody said yes")


def heard(log, words, wait, alive=lambda: True):
    """Waits until ttd.exe has written these words"""
    end = time.time() + wait; t = ""
    while time.time() < end:
        if log.is_file(): t = log.read_bytes().replace(b"\0", b"").decode("utf-8", "replace")
        if words in t: return t
        if "Error" in t or not alive(): break
        time.sleep(.1)
    raise ValueError(f"Time Travel Debugging did not say {words!r}: {t[-400:].strip() or 'nothing at all'}")


def recording(name, pid, during, seconds=0, wait=120):
    """Records a process: during() runs once the recording works; then the process ends by itself, or after `seconds` the recording is stopped"""
    if not TTD.exists(): raise ValueError("Time Travel Debugging is not installed, see the head of travel.py")
    OUT.mkdir(parents=True, exist_ok=True); file, log = OUT / f"{name}.run", OUT / f"{name}.log"
    for f in OUT.glob(f"{name}.*"): f.unlink()
    stop = f"while (-not (Select-String -Quiet 'Recording has started' '{log}')) {{ if ($p.HasExited) {{ exit }}; Start-Sleep -Milliseconds 100 }}; Start-Sleep {seconds}; & '{TTD}' -stop {pid}" if seconds else ""
    rights(f"$p = Start-Process '{TTD}' -ArgumentList '-noUI','-out','\"{file}\"','-attach','{pid}' -WindowStyle Hidden -RedirectStandardOutput '{log}' -PassThru; {stop}")
    heard(log, "Recording has started", 60); time.sleep(.5); got = during(); heard(log, "Full trace dumped", wait + seconds); return file, got


def ask(file, *questions, wait=600):
    """Answers of the debugger to `dx` questions about a recording. Without the index, which is made once, it finds nothing and says so to nobody"""
    if not CDB.exists(): raise ValueError("WinDbg is not installed, see the head of travel.py")
    if not Path(file).is_file(): raise ValueError(f"no recording {Path(file).stem}; there are: {', '.join(p.stem for p in OUT.glob('*.run')) or 'none'}")
    r = subprocess.run([CDB, "-y", "C:\\none", "-z", file, "-c", "!index; " + "; ".join(f".echo ==={i}; {q}" for i, q in enumerate(questions)) + "; .echo ===end; q"], stdin=subprocess.DEVNULL, capture_output=True, text=True, errors="replace", timeout=wait)
    parts = re.split(r"^===(?:\d+|end)\s*$", r.stdout, flags=re.M)
    if len(parts) < len(questions) + 2: raise ValueError(f"the debugger did not answer: {r.stdout[-400:]}")
    return [p.strip() for p in parts[1:len(questions) + 1]]


def rows(text):
    """The rows of a question with .Select(...): one `key : value` for each field, an [0x..] for each row"""
    out = []
    for l in text.splitlines():
        if re.match(r"\s*\[0x[0-9a-f]+\]", l): out.append({})
        elif out and (m := re.match(r"\s+(\w+)\s*: (.*)", l)): out[-1][m[1]] = m[2].strip()
    return out


def number(s): m = re.match(r"(0x[0-9a-fA-F]+|\d+)", s or ""); return int(m[1], 0) if m else None


def function(copy, n=0, say=print):
    import alone
    file = alone.OUT / f"{copy}.copy"
    if not file.is_file(): raise ValueError(f"no copy {copy}: python alone.py copy {copy} FUNCTION")
    (f, given, want), = alone.recorded(file); a = alone.Alone(file)
    def once():
        from exe import Exe
        e = Exe(); nothing = {"name": "nothing", "address": e.start + e.text.index(b"\xC3"), "fields": []}
        for _ in range(5): a.call(nothing); time.sleep(.15)  # a thread that waits for something is only recorded once it has come back: without these the call itself was missing (2026-12-31)
        o = a.many(f, given[n:n + 1])[0]; a.p.stdin.close(); return o
    try: run, (_, _, after, bad) = recording(copy, a.p.pid, once)
    finally: a.__exit__()
    say(f"{run}: {run.stat().st_size / 1e6:.0f} MB, {f['name']}, call {n}: {bad or ('the same as in the game' if all((after[k] == v).all() for k, v in want[n].items()) else 'other values than in the game (surroundings of an older moment)')}"); return run


def place(name, text):
    """An address, or this+0x17c in the recording of a function: the object of its call"""
    if not text.startswith("this"): return int(text, 0)
    import alone
    file = alone.OUT / f"{name}.copy"
    if not file.is_file(): raise ValueError("`this` is only known in the recording of a function")
    return alone.Copy(file).calls[0]["registers"]["ecx"] + int(text[4:].lstrip("+") or "0", 0)


def wrote(name, text, size=4):
    import gamecode
    c = gamecode.code(); a = place(name, text); got = rows(ask(OUT / f"{name}.run", f'dx -r2 @$cursession.TTD.Memory({a:#x},{a + size:#x},"w").Take(200).Select(m => new {{When=m.TimeStart.ToDisplayString(), Ip=m.IP, Place=m.Address, Size=m.Size, Value=m.Value}})')[0])
    def told(v): import struct; return f"{v:#x}" + (f" ({struct.unpack('<f', struct.pack('<I', v & 0xFFFFFFFF))[0]:.7g})" if 0x30000000 < v & 0x7FFFFFFF < 0x50000000 else "")
    return [f"{r.get('When', '?').strip(chr(34)):>12}  {number(r['Ip']):#x} {c.where(number(r['Ip'])) if number(r['Ip']) < 0xDC9000 else 'outside Driver.exe'}  {number(r['Size'])} bytes at {number(r['Place']):#x} = {told(number(r['Value']) or 0)}" for r in got if r.get("Ip")]


def ran(name, text):
    import gamecode
    a = gamecode.code().address(text)
    if a is None: raise ValueError(f"no function is called {text!r}")
    n, first = ask(OUT / f"{name}.run", f'dx -r0 @$cursession.TTD.Memory({a:#x},{a + 1:#x},"e").Count()', f'dx -r2 @$cursession.TTD.Memory({a:#x},{a + 1:#x},"e").Take(20).Select(m => new {{When=m.TimeStart.ToDisplayString(), Thread=m.UniqueThreadId}})')
    return [f"{text} {a:#x} ran {number(n.rsplit(':', 1)[-1].strip()) or 0} times"] + [f"  {r.get('When', '?').strip(chr(34))}  thread {r.get('Thread', '?')}" for r in rows(first)]


def main(a):
    what = a[0] if a else ""
    if what == "function" and len(a) > 1: function(a[1], int(a[2]) if len(a) > 2 else 0)
    elif what == "game" and len(a) > 1:
        import game
        if not (found := game.processes()): raise ValueError("the game is not running")
        file, _ = recording(a[1], found[0][1], lambda: None, float(a[2]) if len(a) > 2 else 2, 600); print(f"{file}: {file.stat().st_size / 1e6:.0f} MB")
    elif what == "wrote" and len(a) > 2: print("\n".join(wrote(a[1], a[2], int(a[3], 0) if len(a) > 3 else 4)) or "Nobody wrote there.")
    elif what == "ran" and len(a) > 2: print("\n".join(ran(a[1], a[2])))
    else: raise SystemExit(__doc__)


if __name__ == "__main__":
    try: main(sys.argv[1:])
    except (ValueError, OSError) as e: raise SystemExit(str(e))

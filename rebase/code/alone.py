"""Functions of Driver.exe without the game: its code is put at its own addresses into a small 32-bit program of ours (alone.cpp), which calls one function with what we give it. The game does not start and its files are only read.

  python alone.py check FILE [NAME ...]    calls the functions again with the inputs of a recording (record.py) and compares their answers bit for bit
  python alone.py call "contact.solve(out:0x10!,speed:0x10,friction:f,...)" speed=1,0,0,0 friction=0.5 ...      one call
  python alone.py copy FILE NAME [--calls 200] [--skip 0]    keeps the whole memory of the running game (about 1 GB) in the middle of a call of NAME, and the next calls of it. With such a copy
                                                  also functions work that follow pointers to other objects: `check` takes it like a recording

Descriptions of functions are those of record.py. A file name without a folder lies in out/calls (recordings) or out/alone (copies), never in git: it is the game's memory.
Without a copy a function finds the program as it lies on the disk: no objects, no memory from the system, no other libraries. What needs them ends with an exception, which is told and hurts nobody.
The call in which a copy was made finds everything as it was: 6 of 6 copies of car.step gave its answer to the last bit. The later calls find the surroundings of that moment, so they are up to 4e-06 away, and contact.change, which reads both bodies of a collision, is right only in the call of the copy itself: --skip chooses it (2026-12-31).
Numbers: the x87 processor counts with 24 bits, as in the game (Direct3D 9 sets it so); with 53 bits 344 of 4748 answers of contact.solve are not the same to the last bit (2026-12-31).
"""
import ctypes, functools, json, struct, subprocess, sys, tempfile, threading, time
from ctypes import wintypes as w
from pathlib import Path
import numpy as np
HERE = Path(__file__).resolve().parent
for p in (HERE, HERE.parent / "common", HERE.parent / "compare"):
    if str(p) not in sys.path: sys.path.insert(0, str(p))
import cpp
from paths import EXE
OUT = HERE / "out/alone"; PAGE = 0x10000; SYSTEM = 0x7FFE0000, 0xFFC00000  # the page that Windows shares with every program, and where its own tables begin
TEXT = ("eax", "ecx", "edx", "ebx", "esi", "edi")

k32 = ctypes.WinDLL("kernel32", use_last_error=True); base = ctypes.WinDLL("kernelbase", use_last_error=True); size_t, ptr = ctypes.c_size_t, ctypes.c_void_p
k32.CreateFileW.restype = w.HANDLE; k32.CreateFileW.argtypes = w.LPCWSTR, w.DWORD, w.DWORD, ptr, w.DWORD, w.DWORD, w.HANDLE; k32.CreateFileMappingW.restype = w.HANDLE; k32.CreateFileMappingW.argtypes = w.HANDLE, ptr, w.DWORD, w.DWORD, w.DWORD, w.LPCWSTR
base.MapViewOfFileNuma2.restype = ptr; base.MapViewOfFileNuma2.argtypes = w.HANDLE, w.HANDLE, ctypes.c_uint64, ptr, size_t, w.ULONG, w.ULONG, w.ULONG


class Alone:
    """The small program with the memory of the game. with Alone() as a: a.call(function, inputs)"""
    def __init__(self, copy=None):
        self.copy = Copy(copy) if copy else None; OUT.mkdir(parents=True, exist_ok=True)
        self.temp = None if copy else tempfile.TemporaryDirectory(prefix="dsf-alone-", ignore_cleanup_errors=True)
        parts = self.copy.parts if copy else [image(Path(self.temp.name) / "image")]; self.start(parts)

    def start(self, parts):
        """parts: [(address, bytes, file, place in the file)], each at a multiple of 64 KB"""
        exe = program(parts); files = {}; best = None
        for file in {f for _, _, f, _ in parts}:  # read and run (0xA0000000); PAGE_EXECUTE_WRITECOPY: what the function changes stays in the small program
            h = k32.CreateFileW(str(file), 0xA0000000, 1, None, 3, 0, None); m = k32.CreateFileMappingW(h, None, 0x80, 0, 0, None); files[file] = h, m
            if not m: raise OSError(f"{file} cannot be put into memory (error {ctypes.get_last_error()})")
        for tries in range(60):  # where Windows puts the stack of a new program is a matter of chance, and it may be in the way: the best of many is kept
            p = subprocess.Popen([exe], stdin=subprocess.PIPE, stdout=subprocess.PIPE, creationflags=0x4 | subprocess.CREATE_NO_WINDOW)  # 4: it waits before its first instruction
            lost = [(at, size) for at, size, file, place in parts if not base.MapViewOfFileNuma2(files[file][1], int(p._handle), place, at, size, 0, 0x80, 0xFFFFFFFF)]
            if best and sum(n for _, n in lost) >= sum(n for _, n in best[1]): gone(p)
            else: best, old = (p, lost), best; old and gone(old[0])
            if not best[1]: break
        for h in files.values(): k32.CloseHandle(h[1]); k32.CloseHandle(h[0])
        p, self.missing = best
        if any(cpp.AT_GAME <= at < cpp.AT_GAME + size_of_image() for at, _ in self.missing): gone(p); raise OSError("the addresses of Driver.exe are taken in a new program")
        ctypes.WinDLL("ntdll").NtResumeProcess(w.HANDLE(int(p._handle))); self.p = p; self.free, self.room = struct.unpack("<2I", self.get(8))
        if self.copy: h = self.copy.head; self.p.stdin.write(struct.pack("<68I", 2, h["thread"], *h["slots"], *h["counts"])); self.p.stdin.flush()

    def lost(self, a): return any(at <= a < at + size for at, size in self.missing)
    def __enter__(self): return self
    def __exit__(self, *_):
        gone(self.p)
        if self.temp: self.temp.cleanup()

    def get(self, n):
        b = self.p.stdout.read(n)
        if len(b) < n: raise OSError(f"the program ended with code {self.p.wait():#x}")
        return b

    def many(self, function, calls, wait=60):
        """[(answer, number, {field: words after}, what went wrong)] of a function (record.described) for many calls: each a dictionary field -> words, or a number for :f and :i.
        `at` in a call: {argument: address}, where the piece lies in the copy; without it in free memory. `registers`: {"eax": 1}"""
        fields = function["fields"]; order, shapes = bytearray(), []; count = 1 + max((f["arg"] for f in fields), default=-1)
        for given in calls:
            args = [0] * count; regs = dict.fromkeys(TEXT, 0) | given.get("registers", {}); free = self.free; writes, reads, places = [], [], {}
            for f in fields:
                n = f["arg"]
                if f["kind"] == "at":
                    if n not in places:
                        a = given.get("at", {}).get(n)
                        if a is None or self.lost(a):  # lost: mostly the stack of the game's thread
                            a, free = free, (free + max(x["size"] for x in fields if x["arg"] == n) + 31) & ~15
                        if free > self.free + self.room: raise ValueError("too much for one call")
                        places[n] = a
                        if n < 0: regs["ecx"] = a
                        else: args[n] = a
                        if n not in given.get("at", {}) and not any(x["arg"] == n and x["when"] == "before" for x in fields): writes.append((a, bytes(f["size"])))
                    if f["when"] == "after": reads.append((f["name"], places[n], f["size"])); continue
                    b = np.asarray(given[f["name"]]); b = (b if b.dtype == np.uint32 else b.astype("<f4")).tobytes()
                    if len(b) != f["size"]: raise ValueError(f"{f['name']} has {f['size']} bytes, not {len(b)}")
                    writes.append((places[n], b))
                else:
                    v = given[f["name"]]; v = v if isinstance(v, (bytes, np.uint32)) else struct.pack("<f", v) if f["kind"] == "f" else struct.pack("<I", int(v) & 0xFFFFFFFF)
                    args[n] = int(v) if isinstance(v, np.uint32) else struct.unpack("<I", v)[0]
            order += struct.pack(f"<9I{count}I", 1, function["address"], *(regs[r] for r in TEXT), count, *args) + struct.pack("<I", len(writes)) + b"".join(struct.pack("<2I", a, len(b)) + b for a, b in writes) + struct.pack("<I", len(reads)) + b"".join(struct.pack("<2I", a, n) for _, a, n in reads); shapes.append(reads)
        def send():
            try: self.p.stdin.write(order); self.p.stdin.flush()
            except OSError: pass  # it has ended; the reader tells
        late = threading.Timer(wait, self.p.kill); late.start(); t = threading.Thread(target=send); t.start(); out = []
        try:
            for reads in shapes:
                bad, where, eax, edx, has, number = struct.unpack("<5Id", self.get(28)); after = {n: np.frombuffer(self.get(size), "<u4") for n, _, size in reads}
                out.append((eax, number if has else None, after, f"exception {bad:#x} at {where:#x}" if bad else None))
        except OSError as e: raise OSError(f"call {len(out)}: {e}" + (f" (no answer in {wait} s)" if not late.is_alive() else "")) from None
        finally: late.cancel(); t.join(5)
        return out

    def call(self, function, wait=10, **given): return self.many(function, [given], wait)[0]


def gone(p):
    p.kill(); p.wait()
    for f in (p.stdin, p.stdout):
        try: f.close()
        except OSError: pass  # something was still to be written into it


@functools.cache
def size_of_image():
    import pefile
    return (pefile.PE(EXE, fast_load=True).OPTIONAL_HEADER.SizeOfImage + PAGE - 1) & -PAGE


def image(file):
    """Driver.exe as Windows would put it into memory, but nothing else done: [address, bytes, file, place]"""
    import pefile
    pe = pefile.PE(EXE, fast_load=True); size = size_of_image(); at = pe.OPTIONAL_HEADER.ImageBase; b = bytearray(size)
    for s in pe.sections: d = s.get_data()[:max(s.Misc_VirtualSize, 1)]; b[s.VirtualAddress:s.VirtualAddress + len(d)] = d
    Path(file).write_bytes(b); return at, size, str(file), 0


def program(parts):
    """The compiled program, at an address that these parts leave free"""
    taken = sorted((a, a + n) for a, n, *_ in parts); at = next((x for x in range(0x10000000, 0x7F000000, 0x1000000) if all(e <= x or a >= x + 0x200000 for a, e in taken)), None)
    if at is None: raise OSError("the copy leaves no room for our program")
    exe = OUT / f"alone-{at:x}.exe"; source = HERE / "alone.cpp"
    if not exe.exists() or exe.stat().st_mtime < source.stat().st_mtime: cpp.build(exe, source, base=at, flags=("/EHa", "/GS-", "/wd4731"))
    return exe


# --- a copy of the running game

SCRIPT = """
const kept = [], word = bytes => { const p = Memory.alloc(4096); kept.push(p); p.writeByteArray(bytes); Memory.protect(p, 4096, 'r-x'); return new NativeFunction(p, 'uint32', []); };  // kept: without it the memory is given back and the game falls (2026-12-31)
const x87 = word([0xD9, 0x7C, 0x24, 0xFC, 0x8B, 0x44, 0x24, 0xFC, 0xC3]), sse = word([0x0F, 0xAE, 0x5C, 0x24, 0xFC, 0x8B, 0x44, 0x24, 0xFC, 0xC3]);  // fnstcw, stmxcsr
const f = %s, most = %d, count = %d; let n = 0, skip = %d;
const hex = (p, size) => Array.from(new Uint8Array(p.readByteArray(size)), b => b.toString(16).padStart(2, '0')).join('');
Interceptor.attach(ptr(f.address), {
  onEnter(args) {
    if (skip-- > 0 || n >= most) return; const c = this.context, i = {what: 'call', n: n++, args: [], registers: {}, before: {}, after: {}};
    for (const r of ['eax', 'ecx', 'edx', 'ebx', 'esi', 'edi']) i.registers[r] = c[r].toUInt32();
    for (let k = 0; k < count; k++) i.args.push(args[k].toUInt32());
    const at = x => ptr(x.arg < 0 ? i.registers.ecx : i.args[x.arg]); this.at = at;
    try { for (const x of f.fields) if (x.when === 'before' && x.kind === 'at') i.before[x.name] = hex(at(x), x.size); } catch (e) { return; }
    if (i.n === 0) { send({what: 'copy', thread: this.threadId, counts: [x87() & 0xffff, sse()]}); recv('go', () => {}).wait(); }  // the thread of this call stands still until the memory is copied
    this.i = i;
  },
  onLeave(answer) {
    const i = this.i; if (!i) return; i.answer = answer.toUInt32();
    try { for (const x of f.fields) if (x.when === 'after') i.after[x.name] = hex(this.at(x), x.size); } catch (e) { return; }
    send(i);
  }
});
"""


class Copy:
    """What `copy` has kept: NAME.copy, a head and the calls; NAME.memory, the pieces of memory one after another"""
    def __init__(self, file):
        file = Path(file); self.head = json.loads(file.read_text("utf-8")); memory = file.with_suffix(".memory"); place = 0; self.parts = []
        for at, size in self.head["parts"]: self.parts.append((at, size, str(memory), place)); place += size
        if not memory.is_file() or memory.stat().st_size != place: raise ValueError(f"{memory} is missing or cut off")
        self.function = self.head["function"]; self.calls = self.head["calls"]

    def holds(self, a): return any(at <= a < at + size for at, size, *_ in self.parts)


def pieces(g):
    """What the game's memory holds, in steps of 64 KB: its own memory, what it shares, and Driver.exe itself. Not the other libraries: those of Windows lie at the same addresses in every program until the next start of the computer"""
    import live
    a, r, steps = PAGE, live.Region(), set(); end_of_game = cpp.AT_GAME + size_of_image()
    while a < live.TOP and live.k32.VirtualQueryEx(g.h, a, ctypes.byref(r), ctypes.sizeof(r)):
        end = r.base + r.size
        if r.state == 0x1000 and (r.type in (0x20000, 0x40000) or r.whole == cpp.AT_GAME): steps.update(range(r.base // PAGE, (min(end, SYSTEM[1]) - 1) // PAGE + 1))
        a = end
    out = []
    for s in sorted(steps - {SYSTEM[0] // PAGE}):  # in small pieces: Windows may need one of them in the new program, and then only that one is lost
        if out and out[-1][0] + out[-1][1] == s * PAGE and out[-1][1] < 1 << 20 and s * PAGE not in (cpp.AT_GAME, end_of_game): out[-1][1] += PAGE
        else: out.append([s * PAGE, PAGE])
    return out


def own_memory(g, thread):
    """(fs:[0x2C], the 64 slots) of a thread of the game: where its variables of its own lie"""
    h = k32.OpenThread(0x40, False, thread); info = (ctypes.c_uint64 * 6)()
    if not h or ctypes.WinDLL("ntdll").NtQueryInformationThread(w.HANDLE(h), 0, info, 48, None): raise OSError("Windows does not tell about the thread")
    k32.CloseHandle(w.HANDLE(h)); block = struct.unpack("<Q", g.read(info[1], 8))[0]  # the one of 64 bits begins with the place of the one of 32 bits
    if g.word(block + 0x18) != block: raise OSError("the block of the thread is not where it was expected")
    return g.word(block + 0x2C), list(struct.unpack("<64I", g.read(block + 0xE10, 256)))


def copy(target, name, calls=200, skip=0, wait=60, say=print):
    """Holds the game in the middle of a call (one thread, about a second), copies its memory and notes this call and the next ones"""
    import frida, live, record
    from exe import Exe
    f = record.described(name); g = live.Game(); target = Path(target); target.parent.mkdir(parents=True, exist_ok=True); told, wrong, ready, done = [], [], threading.Event(), threading.Event(); at = []
    count = 1 + max((x["arg"] for x in f["fields"]), default=-1)
    def heard(m, data):
        i = m.get("payload") or {}
        if m["type"] == "error": wrong.append(m.get("description", "?")); ready.set(); done.set()
        elif i.get("what") == "copy": at.append(i); ready.set()
        elif i.get("what") == "call": told.append(i); len(told) >= calls and done.set()
    s = frida.attach(g.pid); script = s.create_script(SCRIPT % (json.dumps(f), calls, count, skip)); script.on("message", heard); script.load()
    try:
        if not ready.wait(wait) or wrong: raise ValueError(wrong[0] if wrong else f"{f['name']} was not called in {wait} s")
        t0 = time.time(); parts = pieces(g); thread, slots = own_memory(g, at[0]["thread"]); own = Exe(); text = own.text
        with open(target.with_suffix(".memory"), "wb") as out:
            for a, size in parts:
                b = g.read(a, size)
                if len(b) < size: b = b"".join(g.read(q, 0x1000).ljust(0x1000, b"\0") for q in range(a, a + size, 0x1000))  # a part of it is not there
                if a < own.end and a + size > own.start:  # the code as it is on the disk: without the marks of Frida and of our bridge
                    b = bytearray(b); lo, hi = max(a, own.start), min(a + size, own.end); b[lo - a:hi - a] = text[lo - own.start:hi - own.start]
                out.write(b)
        script.post({"type": "go"}); say(f"{sum(n for _, n in parts) / 1e6:.0f} MB in {time.time() - t0:.1f} s"); done.wait(wait)
    finally: script.post({"type": "go"}); s.detach()
    if wrong: raise ValueError(wrong[0])
    told.sort(key=lambda i: i["n"]); target.with_suffix(".copy").write_text(json.dumps({"function": f, "parts": parts, "thread": thread, "slots": slots, "counts": at[0]["counts"], "calls": told}), "utf-8"); return target.with_suffix(".copy")


# --- against the original

def recorded(file):
    """[(function, [call for Alone.many], [{field: words after}])] of a recording or a copy"""
    words = lambda h: np.frombuffer(bytes.fromhex(h), "<u4")
    if Path(file).suffix == ".copy":
        c = Copy(file); f = c.function; given, want = [], []
        for i in c.calls:
            one = {x["name"]: np.uint32(i["args"][x["arg"]]) if x["kind"] != "at" else words(i["before"][x["name"]]) for x in f["fields"] if x["when"] == "before"}
            given.append(one | {"registers": i["registers"], "at": {x["arg"]: i["registers"]["ecx"] if x["arg"] < 0 else i["args"][x["arg"]] for x in f["fields"] if x["kind"] == "at"}}); want.append({n: words(h) for n, h in i["after"].items()})
        return [(f, given, want)]
    from record import Calls
    t = Calls(file); out = []
    for f in t.functions:
        got = t.of(f["name"]); alone = {x["name"] for x in f["fields"] if x["kind"] != "at"}
        out.append((f, [{n: v[0] if n in alone else v for (n, when), v in k.items() if when == "before"} for _, _, k in got], [{n: v for (n, when), v in k.items() if when == "after"} for _, _, k in got]))
    return out


def far(a, b):
    """The largest difference of two pieces, as a part of their largest number. Words that are no numbers (addresses, counters) must be the same"""
    x, y = a.view("<f4").astype(float), b.view("<f4").astype(float); sound = np.isfinite(x) & np.isfinite(y) & (np.abs(x) < 1e9) & (np.abs(y) < 1e9)
    if (a != b)[~sound].any(): return float("inf")
    return float(np.max(np.abs(x - y)[sound], initial=0) / max(np.max(np.abs(y[sound]), initial=0), 1e-30))


def check(file, names=(), say=print):
    """{function: (calls, the same to the last bit, stopped by an exception)}"""
    copy_ = Path(file) if Path(file).suffix == ".copy" else None; out = {}
    for f, given, want in recorded(file):
        if names and f["name"] not in names or not given: continue
        same = stopped = 0; worst, why, changes, own = 0., {}, 0, ""
        with Alone(copy_) as a:
            if a.missing: say(f"  {len(a.missing)} pieces of the copy found no room, {sum(n for _, n in a.missing) / 1e6:.1f} MB")
            for k, (g, right, (answer, _, after, bad)) in enumerate(zip(given, want, a.many(f, given))):
                if bad: stopped += 1; why[bad] = why.get(bad, 0) + 1; continue
                d = max((far(after[n], v) for n, v in right.items()), default=0.); same += all((after[n] == v).all() for n, v in right.items()); worst = max(worst, d); own = own if k or not copy_ else "; the call in which the copy was made: " + ("the same to the last bit" if not d else f"{d:.2g} away"); changes += any(n not in g or (np.asarray(g[n]) != v).any() for n, v in right.items())
        out[f["name"]] = len(given), same, stopped
        say(f"{f['name']} {f['address']:#x}: {len(given)} calls, {same} the same to the last bit" + ("" if same + stopped == len(given) else ", the others differ" + (" also in words that are no numbers" if worst == float("inf") else f" by at most {worst:.2g} of their largest number")) + f"; {changes} change something" + own + (f"; {stopped} stopped: " + ", ".join(f"{k} ({n})" for k, n in sorted(why.items(), key=lambda x: -x[1])[:3]) if stopped else ""))
    return out


def main(a):
    def file(x): return next((p for p in (Path(x), OUT / x, OUT / f"{x}.copy", HERE / "out/calls" / x, HERE / "out/calls" / f"{x}.calls") if p.is_file()), Path(x))
    what = a[0] if a else ""
    if what == "check" and len(a) > 1: check(file(a[1]), a[2:])
    elif what == "call" and len(a) > 1:
        import record
        f = record.described(a[1]); kinds = {x["name"]: x for x in f["fields"]}; given = {}
        for n, v in (x.split("=", 1) for x in a[2:]):
            if n not in kinds: raise ValueError(f"{n} is no argument, there are {', '.join(kinds)}")
            given[n] = np.array([float(x) for x in v.split(",")], "<f4") if kinds[n]["kind"] == "at" else int(v, 0) if kinds[n]["kind"] == "i" else float(v)
        if lost := [n for n, x in kinds.items() if x["when"] == "before" and n not in given]: raise ValueError(f"missing: {', '.join(lost)}")
        with Alone() as p: answer, number, after, bad = p.call(f, **given)
        print(bad or f"answer {record.told(np.uint32(answer))}" + (f", on the x87 stack {number:.9g}" if number is not None else "") + "".join(f"\n  {n}: {' '.join(record.told(x) for x in v)}" for n, v in after.items()))
    elif what == "copy" and len(a) > 2: number = lambda n, d: int(a[a.index(n) + 1]) if n in a else d; print(copy(OUT / a[1], a[2], number("--calls", 200), number("--skip", 0)))
    else: raise SystemExit(__doc__)


if __name__ == "__main__":
    try: main(sys.argv[1:])
    except (ValueError, OSError) as e: raise SystemExit(str(e))

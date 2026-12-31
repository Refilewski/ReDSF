"""The running game under the names of the database: fields of its objects, and which functions run. The game is not stopped and nothing in it changes by hand.

    place:  game, abilities, ram        an object: the main one, a part of it, or one found in the memory by its table of virtual functions
            ram@0x2A010000              one of several, or any address with a kind; 0x1D726E0 is an address alone
            game+688*+4   ram.charge    a field: its name or +offset, * goes where a pointer leads
"""
import ctypes, os, re, struct, sys, time
from ctypes import wintypes as w
import numpy as np
import gamecode
import game as program
from paths import REBASE

k32 = ctypes.WinDLL("kernel32", use_last_error=True); k32.OpenProcess.restype = w.HANDLE; k32.ReadProcessMemory.argtypes = w.HANDLE, ctypes.c_void_p, ctypes.c_void_p, ctypes.c_size_t, ctypes.POINTER(ctypes.c_size_t)
MAIN, TOP = 0xFE7228, 0xFFFF0000


class Region(ctypes.Structure):
    _fields_ = [("base", ctypes.c_size_t), ("whole", ctypes.c_size_t), ("first", w.DWORD), ("part", w.WORD), ("size", ctypes.c_size_t), ("state", w.DWORD), ("protect", w.DWORD), ("type", w.DWORD)]
k32.VirtualQueryEx.argtypes = w.HANDLE, ctypes.c_size_t, ctypes.POINTER(Region), ctypes.c_size_t


class Game:
    def __init__(self, pid=None):
        if pid is None:
            if not (found := program.processes()): raise ValueError("the game is not running. The user starts it, or the tool start_game of dsf-pair.")
            age, pid = found[0]
            if age < program.FIRST: raise ValueError(f"the game has been running for only {age:.0f} s, this may be its first process, which goes away. Ask again in {program.FIRST - age:.0f} s.")
        self.pid, self.c = pid, gamecode.code(); self.h = w.HANDLE(k32.OpenProcess(0x410, False, pid))  # only questions and reading
        if not self.h: raise OSError(f"Windows does not let me read process {pid} (error {ctypes.get_last_error()})")
        self.tables = {int(i, 16): i for (i,) in self.c.ask("SELECT DISTINCT object FROM slot")}

    def __del__(self):
        if getattr(self, "h", None): k32.CloseHandle(self.h)

    # --- memory

    def read(self, a, n):
        """Bytes, fewer when the memory ends earlier"""
        b, got = ctypes.create_string_buffer(n), ctypes.c_size_t(); k32.ReadProcessMemory(self.h, a, b, n, ctypes.byref(got)); return b.raw[:got.value]

    def word(self, a): b = self.read(a, 4) if 0x10000 <= a < TOP else b""; return struct.unpack("<I", b)[0] if len(b) == 4 else None

    def heap(self):
        """The game's own memory that can be written: (address, bytes)"""
        a, r = 0x10000, Region()
        while a < TOP and k32.VirtualQueryEx(self.h, a, ctypes.byref(r), ctypes.sizeof(r)):
            if r.state == 0x1000 and r.type == 0x20000 and r.protect & 0xCC and not r.protect & 0x100:
                for p in range(r.base, min(r.base + r.size, TOP), 1 << 26): yield p, self.read(p, min(1 << 26, r.base + r.size - p))
            a = r.base + r.size

    def found(self, kind):
        """[(address, kind)] of the objects of this kind and of those made from it"""
        kinds = [kind]
        for k in kinds: kinds += [h for (h,) in self.c.ask("SELECT id FROM object WHERE bases = ?", k) if h not in kinds]
        marks = {int(k, 16): k for k in kinds if re.fullmatch("[0-9a-f]+", k) and int(k, 16) in self.tables}; out = []
        if not marks: raise ValueError(f"{self.c.object(kind)} has no table of virtual functions, so it cannot be found by itself. Give its place, one of: {', '.join(self.ways(kind)) or 'none is known'}")
        want = np.array(sorted(marks), "<u4")
        for p, b in self.heap():
            v = np.frombuffer(b, "<u4", len(b) // 4)
            for i in np.flatnonzero(np.isin(v, want)): out.append((p + 4 * int(i), marks[int(v[i])]))
        return out

    def ways(self, kind, limit=12):
        """Fields that lead to objects of a kind, from objects that can be found"""
        out = []
        for k in self.c.pieces(kind)[1:]:
            if (m := re.fullmatch(r"(.+)\+([0-9a-f]+)([*&]?)", k)) and (int(m[1], 16) in self.tables if re.fullmatch("[0-9a-f]+", m[1]) else m[1] == "game"): out.append(f"{self.c.object(m[1])}+{m[2]}{m[3] if m[1] != 'game' else '*'}")
        return sorted(out, key=lambda s: (s[:2] == "C_", len(s)))[:limit]

    # --- places

    def kind(self, a, known=None):
        """What lies at an address: an id of the database, or None"""
        return self.tables.get(self.word(a) or 0) or known

    def place(self, text):
        """(address, kind or None) of a place written as above"""
        t = text.strip(); c = self.c
        if (a := c.known.get(t.lower())) is not None and t.lower() != "game": return a, None
        m = re.match(r"(0x[0-9a-fA-F]+|[A-Za-z_]\w*)(?:@(0x[0-9a-fA-F]+))?", t)
        if not m: raise ValueError(f"{text!r} is not a place")
        rest = t[m.end():]; name = m[1]
        if m[2]:
            a, k = int(m[2], 16), c.thing(name)
            if not k: raise ValueError(f"no object is called {name!r}")
        elif name[:2].lower() == "0x": a = int(name, 16); k = self.kind(a)
        else:
            if not (k := c.thing(name)): raise ValueError(f"nothing is called {name!r}")
            if name == "game" or (g := re.fullmatch(r"game\+([0-9a-f]+)", k)):
                a = self.word(MAIN)
                if not a: raise ValueError("the game has not made its main object yet")
                if name != "game": a = self.word(a + int(g[1], 16)); k = self.kind(a or 0, k)
            elif name in c.n.place: a, _ = self.place(c.n.place[name])
            else:
                all = self.found(k)
                if len(all) != 1: raise ValueError(f"{len(all)} objects {name} are in the memory" + (": " + ", ".join(f"{c.object(k)}@{a:#x}" for a, k in all[:20]) if all else " now"))
                a, k = all[0]
        while rest:
            if not (m := re.match(r"(?:\+(?:0x)?([0-9a-fA-F]+)|\.([A-Za-z_]\w*))([*&]?)", rest)): raise ValueError(f"I do not understand {rest!r} in {text!r}")
            rest = rest[m.end():]
            if not a: raise ValueError(f"{t[:len(t) - len(rest) - len(m[0])]} is empty (0) now")
            if m[2]:
                at = next((o for o, (n, _) in (c.members(k) if k else {}).items() if n.lower() == m[2].lower()), None)
                if at is None: raise ValueError(f"no field {m[2]} is known in {c.object(k) if k else 'an unknown object'}; there are: {', '.join(n for n, note in (c.members(k) if k else {}).values() if note is not None) or 'none'}")
            else: at = int(m[1], 16)
            if m[3] == "*": a = self.word(a + at)
            else: a += at
            if m[3] or not rest:
                inner = c.id(f"game+{at:x}" if k == "game" else f"{k}+{at:x}{m[3] or '&'}") if k else None
                k = self.kind(a or 0, inner if inner and (inner in c.nick or c.one("SELECT 1 FROM object WHERE id = ?", inner)) else None) if m[3] else None
        if a is None: raise ValueError(f"{text} leads nowhere now")
        return a, k

    # --- values

    def told(self, v):
        """What a pointer leads to"""
        c = self.c
        if 0x401000 <= v < 0xDC9000: return c.where(v)
        if s := c.one("SELECT s FROM text WHERE a = ?", v): return f'"{s[:60]}"'
        if v in self.tables: return f"the table of {c.object(self.tables[v])}"
        k = self.kind(v) if 0x10000 <= v < TOP and not v & 3 else None; return k and c.object(k)

    def value(self, v, letters="", follow=True):
        """A word of the memory as a person would write it"""
        real = struct.unpack("<f", struct.pack("<I", v))[0]; near = 1e-6 < abs(real) < 1e9
        if v == 0: return "0"
        if "f" in letters and near and (letters == "f" or v > 0xFFFF): return f"{real:.6g}"
        if follow and (t := self.told(v)): return f"{v:#x} {t}"
        if v < 1 << 20: return str(v)
        if v > 0xFFFF0000: return str(v - (1 << 32))
        return f"{real:.6g}" if near and "p" not in letters and not (set(letters) & set("iw") and self.word(v) is not None) else f"{v:#x}"

    def fields(self, k, size):
        """[(offset, letters, name)] to look at: those that functions use, or every word"""
        if not k: return [(o, "", "") for o in range(0, size, 4)]
        lay, names = self.c.layout(k), self.c.members(k); known = {o & ~3 for o in lay} | {o & ~3 for o, (_, note) in names.items() if note is not None}
        def letters(o): return "".join(sorted({l for at in range(o, o + 4) for l, _ in lay.get(at, {})}))
        def name(o): return " ".join(f"{names[at][0]}{f'(+{at - o})' if at - o else ''}" for at in range(o, o + 4) if at in names and names[at][1] is not None)
        return [(o, letters(o), name(o)) for o in sorted(known) if o < size]

    def size(self, k): f = self.fields(k, 1 << 20); return min(f[-1][0] + 4, 0x4000) if f else 0x100

    def show(self, text, size=None, limit=150):
        a, k = self.place(text); size = size or (self.size(k) if k else 4 if re.search(r"[+.][^+.*&]+$", text) else 0x100); b = self.read(a, size)
        if len(b) < 4: raise ValueError(f"{text} = {a:#x} cannot be read")
        self.last = {**getattr(self, "last", {}), a: (time.time(), b)}
        if size == 4: v = struct.unpack("<I", b)[0]; at = re.search(r"\.(\w+)$", text); r = struct.unpack("<f", b)[0]; return f"{text} at {a:#x} = {self.value(v)}" + (f"   (as a float {r:.6g})" if 1e-6 < abs(r) < 1e9 and f"{r:.6g}" != self.value(v) else "")
        rows, empty, c = [], 0, self.c
        for o, l, n in self.fields(k, len(b) & ~3):
            v = struct.unpack_from("<I", b, o)[0]
            if v == 0 and not n: empty += 1; continue
            s = self.value(v, l) if not l or set(l) - set("bw") else " ".join(f"{x:02x}" for x in b[o:o + 4]); to = k and c.id(f"game+{o:x}" if k == "game" else f"{k}+{o:x}*")
            rows.append(f"  +{o:#05x} {n:<20} {s}" + (f" {c.object(to)}" if s == f"{v:#x}" and to in c.nick else ""))
        return "\n".join([f"{text} at {a:#x}: {self.c.object(k) if k else 'unknown kind'}", *gamecode.many(rows, limit)] + ([f"  {empty} other fields are 0"] if empty else []))

    def compared(self, text, k, old, samples):
        """Lines for the words that differ. samples: later states of the same memory"""
        n = min(map(len, [old, *samples])) // 4; m = np.stack([np.frombuffer(b, "<u4", n) for b in [old, *samples]]); moved = np.flatnonzero((m != m[0]).any(0)); known = {o: (l, s) for o, l, s in self.fields(k, 4 * n)} if k else {}; out = []
        for i in moved:
            col = m[:, i]; o = 4 * int(i); l, name = known.get(o, ("", "")); times = int((col[1:] != col[:-1]).sum()); r = col.view("<f4") if col.dtype.byteorder in "=<" else col
            if "f" not in l and ("i" in l or "b" in l or not ((np.abs(r) > 1e-6) & (np.abs(r) < 1e9) | (r == 0)).all()): r = col.view("<i4"); say = lambda x: self.value(int(x) & 0xFFFFFFFF, l or "i")
            else: say = lambda x: f"{x:.6g}"
            out.append(f"  +{o:#05x} {name:<20} {say(r[0])} -> {say(r[-1])}" + (f"   between {say(r.min())} and {say(r.max())}, changed {times} times" if times > 1 else ""))
        return out

    def watch(self, text, seconds, size=None, limit=120):
        a, k = self.place(text); size = size or (self.size(k) if k else 0x400); all = [self.read(a, size)]; end = time.perf_counter() + min(seconds, 50)
        while time.perf_counter() < end: time.sleep(1 / 90); all.append(self.read(a, size))
        self.last = {**getattr(self, "last", {}), a: (time.time(), all[-1])}; rows = self.compared(text, k, all[0], all[1:])
        return "\n".join([f"{text} at {a:#x}: {self.c.object(k) if k else 'unknown kind'}, {len(all)} looks in {min(seconds, 50):g} s, {len(rows)} of {size // 4} words changed", *gamecode.many(rows, limit)])

    def since(self, text, size=None, limit=120):
        a, k = self.place(text); was = getattr(self, "last", {}).get(a)
        if not was: return self.show(text, size) + "\n  (the first look; ask again with changes to see what is different)"
        b = self.read(a, len(was[1])); self.last[a] = (time.time(), b); rows = self.compared(text, k, was[1], [b])
        return "\n".join([f"{text} at {a:#x}: {self.c.object(k) if k else 'unknown kind'}, different from the look {time.time() - was[0]:.0f} s ago: {len(rows)} of {len(was[1]) // 4} words", *gamecode.many(rows, limit)])


_game = None
def running():
    """The running game, the same object as long as it lives: it remembers the last looks"""
    global _game; pid = (program.processes() or [(0, None)])[0][1]
    if not _game or _game.pid != pid or _game.c is not gamecode.code(): old = _game; _game = Game(); _game.last = old.last if old and old.pid == pid and hasattr(old, "last") else {}
    return _game


def writers(place, seconds, size=4, reads=False):
    """Which instructions write a field of the running game (fieldwatch.py, by GPT 2026-12-30): traps of the processor on every thread. The object must stay where it is, and nothing else may use such traps"""
    import fieldwatch
    g = running(); return fieldwatch.watch(g.pid, lambda: g.place(place)[0], seconds, size, reads, g.c, g.read)


# --- which functions run

def safe(c, libraries=False):
    """Beginnings of functions where a byte may be changed. Some tables of the database are in truth texts in UTF-16 (0x410042 is "BA"): a byte changed there broke an instruction, and the game closed (2026-12-27).
    Without other people's libraries (gamecode.LIBRARIES): the network works by itself at any time and hides what is looked for. The last of them never: exceptions run through it"""
    start = {a for (a,) in c.ask("SELECT a FROM function")}; called = {a for (a,) in c.ask("SELECT dst FROM call WHERE kind = 'call'")}; other = {a for (a,) in c.ask("SELECT f FROM slot UNION SELECT f FROM lua")} - called
    def text(a): return all(32 <= w < 127 for w in (a & 0xFFFF, a >> 16))
    return sorted(a for a in start & called | {a for a in start & other if not a & 15 and not text(a)} if not (gamecode.library(a) if not libraries else a >= gamecode.LIBRARIES[-1][0]))


ran, told, armed = set(), [], False  # all functions told so far, those of the last answer
def first_calls(again=False, end=False, libraries=False):
    """Functions that have run for the first time since the last question, through the bridge of compare/"""
    global told, armed
    if str(REBASE / "compare") not in sys.path: sys.path.insert(0, str(REBASE / "compare"))
    import bridge
    c = gamecode.code(); bridge.attach(5)
    if end: bridge.ask(bridge.FIRST, b"end"); ran.clear(); told, armed = [], False; return "The game has its own code back."
    def wait(some): return int(bridge.ask(bridge.FIRST, struct.pack(f"<{len(some)}I", *some)))
    try: got = [a for a, in struct.iter_unpack("<I", bridge.ask(bridge.FIRST))]
    except bridge.Problem as e:
        if "nothing waits" not in str(e): raise
        got = None
    if got is None or not armed:
        n = wait(safe(c, libraries))
        ran.clear(); armed = True; return f"{n} functions wait for their first call. Now the usual things for a while (drive, brake, turn), then ask: these are the usual ones. Then the thing that is looked for, and ask again. At the end: end=true."
    if again: n = wait(told); return f"The {n} functions of the last answer wait again: ask now and then to see whether they run only when it happens."
    ran.update(got); told = got or told
    if len(got) > 400: return f"{len(got)} functions have run since the last question, too many to list: the usual ones. Now do the thing that is looked for and ask again."
    return tree(c, got) if got else "No function has run for the first time since the last question."


last_lines = []
def first_lines(again=False, end=False):
    """Lines of the game's scripts that have run for the first time since the last question, through the bridge of compare/"""
    global last_lines
    if str(REBASE / "compare") not in sys.path: sys.path.insert(0, str(REBASE / "compare"))
    import bridge
    bridge.attach(5)
    if end: bridge.ask(bridge.LINES, b"end"); last_lines = []; return "The scripts are no longer followed."
    try: got = [l.split(" ", 3) for l in bridge.ask(bridge.LINES).decode("utf-8", "replace").splitlines()]
    except bridge.Problem as e:
        if "nothing waits" not in str(e): raise
        bridge.ask(bridge.LINES, b"start"); last_lines = []; return "The scripts are followed. Now the usual things for a while (drive, brake, turn), then ask: these are the usual lines. Then the thing that is looked for, and ask again. At the end: end=true."
    got = [(int(a), int(b), int(s), f.lstrip("@=")) for a, b, s, f in got]
    if again: bridge.ask(bridge.LINES, b"".join(struct.pack("<2I", s, a) for a, _, s, _ in last_lines)); return f"The {len(last_lines)} lines of the last answer are told again when they run: ask now and then to see whether they run only when it happens."
    last_lines = got or last_lines
    if len(got) > 1500: return f"{len(got)} lines of scripts have run since the last question, too many to list: the usual ones. Now do the thing that is looked for and ask again."
    return scripts(gamecode.code(), got) if got else "No line of a script has run for the first time since the last question."


def scripts(c, got):
    """Lines by file and function: [(line, first line of the function, sum, file)]"""
    files, out = {}, []
    for a, first, _, f in got: files.setdefault(f, {}).setdefault(first, set()).add(a)
    for f, functions in files.items():
        path = re.sub(r"[\\/]+", "/", f).lower(); name = path.rsplit("/", 1)[-1]; same = [x for x in c.ask("SELECT REPLACE(LOWER(path), '\\', '/'), s FROM script WHERE path LIKE ?", "%" + name) if x[0].rsplit("/", 1)[-1] == name] if name.endswith(".lua") else []
        s = max(same, key=lambda x: len(os.path.commonprefix([x[0][::-1], path[::-1]])), default=(None, ""))[1]; names = {int(n): t.strip() for t, n in re.findall(r"^(.*) -- line (\d+)$", s, re.M)}; out.append(path)
        for first, lines in sorted(functions.items()):
            runs = []
            for a in sorted(lines):
                if runs and a == runs[-1][1] + 1: runs[-1][1] = a
                else: runs.append([a, a])
            out.append(f"  {names.get(first, 'function') if first else 'the file itself'} (from line {first}): " + ", ".join(str(a) if a == b else f"{a}-{b}" for a, b in runs))
    return f"{len(got)} lines of scripts have run for the first time since the last question. A whole function: python rebase/missions/luaread.py NAME -f LINE\n" + "\n".join(gamecode.many(out, 200))


def tree(c, got):
    """New functions under those that call them"""
    new = set(got); marks = ",".join(map(str, got)); below = {}; above = {}
    for a, b in c.ask(f"SELECT DISTINCT src, dst FROM call WHERE dst IN ({marks})"): (below.setdefault(a, []) if a in new else above.setdefault(b, [])).append(b if a in new else a)
    out, seen = [], set()
    def put(f, deep):
        first = f not in seen; seen.add(f); from_ = [c.function(a) for a in above.get(f, []) if a in ran]; out.append("  " * deep + f"{f:#x} {c.function(f)}" + (f"   called by {', '.join(gamecode.many(from_, 3))}, which run already" if from_ and not deep else "") + ("" if first else " (above)"))
        if first and deep < 12:
            for g in dict.fromkeys(below.get(f, [])): put(g, deep + 1)
    inner = {g for f in got for g in below.get(f, []) if g != f}
    for f in [f for f in got if f not in inner] + got:
        if f not in seen: put(f, 0)
    return "\n".join([f"{len(got)} functions have run for the first time since the last question:", *gamecode.many(out, 200)])

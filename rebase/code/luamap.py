"""Everything that the Lua of the running game holds, written down with the makers' own names: tables, values, functions with their addresses in Driver.exe, objects of the program behind Lua's values.

Only reads the memory from outside: nothing runs in the game, so also what a script cannot reach is seen (hidden variables of functions, the registry, waiting coroutines).
The result, lua.txt and lua.db, lies beside the database of gamecode.py: it is the game's data, never publish it.
"""
import re, sqlite3, struct, time
from collections import Counter, deque
import gamecode

STATE, FIRST, END = 0x122B498, 0x401000, 0xDC9000  # where the program keeps its Lua; its code
TEXT, FILE = gamecode.FOLDER / "lua.txt", gamecode.FOLDER / "lua.db"
KINDS = "nil boolean pointer number string table function userdata thread".split()
WORD = re.compile(r"[A-Za-z_]\w*$")


class Memory:
    """Memory in pieces of 64 KB that are read once: quick, and nearly one moment"""
    def __init__(self, game): self.game, self.pages = game, {}
    def bytes(self, a, n):
        out = b""
        while n > 0:
            p, o = a & ~0xFFFF, a & 0xFFFF
            if p not in self.pages: self.pages[p] = self.piece(p)
            b = self.pages[p][o:o + n]; k = min(n, 0x10000 - o)
            if len(b) < k: raise ValueError(f"{a:#x} cannot be read")
            out += b; a += k; n -= k
        return out
    def piece(self, p):
        if len(b := self.game.read(p, 0x10000)) == 0x10000: return b
        b = b""
        for q in range(p, p + 0x10000, 0x1000): b += self.game.read(q, 0x1000).ljust(0x1000, b"\0")  # a part of it is not there
        return b
    def words(self, a, n): return struct.unpack(f"<{n}I", self.bytes(a, 4 * n))
    def word(self, a): return self.words(a, 1)[0]


class Map:
    """Goes through all that can be reached, the nearest first, so that everything gets its shortest name. Lua 5.1.2 with numbers of 4 bytes, layout read from the game's own functions (names.txt)"""
    def __init__(self, game, most=3_000_000):
        self.g, self.m, self.rows, self.seen, self.bad, self.most = game, Memory(game), [], {}, Counter(), most; self.c = game.c
        state = self.m.word(STATE)
        if not state: raise ValueError("the game has not started its Lua yet")
        all = self.m.word(state + 0x10); self.queue = deque(); self.globals = self.m.word(state + 0x44)
        self.add("_G", state + 0x44); self.add("registry", all + 0x5C); self.seen.setdefault(state, "main"); self.queue.append((8, state, "main"))
        for t, kind in enumerate(KINDS):
            if mt := self.m.word(all + 0x7C + 4 * t): self.held(f"<{kind}>", 5, mt)
        while self.queue and len(self.rows) < self.most:
            kind, a, path = self.queue.popleft()
            try: getattr(self, KINDS[kind])(a, path)
            except (ValueError, struct.error, RecursionError): self.bad[KINDS[kind]] += 1  # the game changed it meanwhile

    def text(self, a):
        head = self.m.bytes(a, 16); n = struct.unpack_from("<I", head, 12)[0]
        if head[4] != 4 or n > 1 << 24: raise ValueError("not a text")
        return self.m.bytes(a + 16, n).decode("utf-8", "replace")

    def add(self, path, cell):
        """A value of 8 bytes: what it is and its kind"""
        v, kind = self.m.words(cell, 2); self.held(path, kind, v)

    def held(self, path, kind, v):
        if kind == 0: return
        if kind > 8: self.bad["unknown kind"] += 1; return
        if kind == 1: said = "true" if v & 0xFF else "false"
        elif kind == 2: said = self.object(v) or f"{v:#x}"
        elif kind == 3: said = f"{struct.unpack('<f', struct.pack('<I', v))[0]:.7g}"
        elif kind == 4:
            try: said = self.text(v)
            except ValueError: self.bad["string"] += 1; return
        elif v in self.seen: self.rows.append((path, KINDS[kind], self.known(kind, v), self.code(kind, v))); return
        else:
            self.seen[v] = path
            try: right = self.m.bytes(v + 4, 1)[0] == kind
            except ValueError: right = False
            if not right: self.bad[KINDS[kind]] += 1; return
            self.queue.append((kind, v, path)); self.rows.append((path, KINDS[kind], self.known(kind, v, True), self.code(kind, v))); return
        self.rows.append((path, KINDS[kind], said, None))

    def code(self, kind, a):
        """The address in Driver.exe of a function written in C++"""
        try: return f if kind == 6 and self.m.bytes(a + 6, 1)[0] and FIRST <= (f := self.m.word(a + 0x10)) < END else None
        except ValueError: return None

    def known(self, kind, a, first=False):
        """What to say about a table, a function, an object"""
        try:
            if kind == 6:
                if self.m.bytes(a + 6, 1)[0]: return f"{(f := self.m.word(a + 0x10)):#x} {self.c.function(f)}"
                p = self.m.word(a + 0x10); return f"{self.text(self.m.word(p + 0x20)).lstrip('@')}:{self.m.word(p + 0x3C)}"
            if kind == 7: said = self.behind(a)
            else: said = ""
        except ValueError: return "?"
        return said if first else f"{said} (= {self.seen[a]})".strip()

    def object(self, a):
        """The kind of the program's object at an address, from its table of virtual functions"""
        try: k = self.g.tables.get(self.m.word(a)) if 0x10000 <= a < 0xFFFF0000 and not a & 3 else None
        except ValueError: return None
        return k and f"{a:#x} {self.c.object(k)}"

    def behind(self, a):
        """What a userdata holds: an object of the program (in it, or its first words lead there), or numbers"""
        size = self.m.word(a + 0x10); n = min(size, 16)
        if n >= 4 and (o := self.object(a + 0x20)): return "holds " + o
        if size == 24: return "vector " + " ".join(map(self.number, self.m.words(self.m.word(a + 0x20), 4)))  # of the library vec: a pointer to its four numbers, which lie in it or in a matrix
        for i in range(n // 4):
            if o := self.object(self.m.word(a + 0x20 + 4 * i)): return f"+{4 * i} -> {o}"
        return ("matrix " if size == 64 else "") + " ".join(map(self.number, self.m.words(a + 0x20, min(size, 1024) // 4)))

    @staticmethod
    def number(w): r = struct.unpack("<f", struct.pack("<I", w))[0]; return "0" if w << 1 & 0xFFFFFFFF == 0 else f"{r:.7g}" if 1e-6 < abs(r) < 1e9 else str(w) if w < 0x10000 else f"{w:#x}"

    # --- what lies in each kind

    def table(self, a, path):
        _, _, meta, cells, nodes, _, _, n = self.m.words(a, 8); inside = "" if path == "_G" else path
        if n > 1 << 22: raise ValueError("not a table")
        if meta: self.held(path + "<meta>", 5, meta)
        for i in range(n): self.add(f"{path}[{i + 1}]", cells + 8 * i)
        for i in range(1 << min(self.m.bytes(a + 7, 1)[0], 22)):
            v, kind, k, key, _ = self.m.words(nodes + 20 * i, 5)
            if not kind or key > 8: continue
            if key == 4: s = self.text(k); s = (f"{inside}.{s}" if inside else s) if WORD.match(s) else f"{path}[{s!r}]"
            elif key == 3: s = f"{path}[{struct.unpack('<f', struct.pack('<I', k))[0]:.7g}]"
            elif key == 1: s = f"{path}[{'true' if k & 0xFF else 'false'}]"
            else:
                if key > 4 and k not in self.seen: self.held(f"{path}<key {k:x}>", key, k)
                s = f"{path}[{self.seen.get(k) or hex(k)}]"
            self.held(s, kind, v)

    def function(self, a, path):
        c, n = self.m.bytes(a + 6, 2); env = self.m.word(a + 0xC)
        if env and env != self.globals and env not in self.seen: self.held(path + "<env>", 5, env)  # one table for a whole module: said once
        if c: [self.add(f"{path}<{i + 1}>", a + 0x14 + 8 * i) for i in range(n)]; return
        p = self.m.word(a + 0x10); names, many = self.m.word(p + 0x1C), self.m.word(p + 0x24)
        for i in range(n):
            up = self.m.word(a + 0x14 + 4 * i); s = self.text(self.m.word(names + 4 * i)) if names and i < many else i + 1; self.add(f"{path}<{s}>", self.m.word(up + 8))

    def userdata(self, a, path):
        _, _, meta, env = self.m.words(a, 4)
        if meta: self.held(path + "<meta>", 5, meta)
        if env and env != self.globals and env not in self.seen: self.held(path + "<env>", 5, env)

    def thread(self, a, path):
        top, stack = self.m.word(a + 8), self.m.word(a + 0x20)
        if (g := self.m.word(a + 0x44)) and g != self.globals: self.held(path + "<globals>", 5, g)
        for i in range(max(0, min((top - stack) // 8, 1 << 16))): self.add(f"{path}<stack {i}>", stack + 8 * i)


def write(game, text=TEXT, file=FILE):
    """Reads all of it, saves both files, tells what was found"""
    start = time.time(); m = Map(game); rows = sorted(set(m.rows), key=lambda r: (r[0].lower(), r)); c = game.c
    if not rows: raise ValueError("nothing was found in the game's Lua")
    def line(s): return s.replace("\\", "\\\\").replace("\r", "\\r").replace("\n", "\\n")
    text.write_text("\n".join(f"{line(p)}  {k}  {line(v)}".rstrip() for p, k, v, _ in rows) + "\n", encoding="utf-8")
    db = sqlite3.connect(file, timeout=10)  # written over and not replaced: another program (the MCP server) may have it open
    with db:
        for order in ("BEGIN", "DROP TABLE IF EXISTS value", "CREATE TABLE value(path TEXT, kind TEXT, said TEXT, f INT)", "CREATE INDEX byf ON value(f)", "CREATE INDEX bypath ON value(path COLLATE NOCASE)"): db.execute(order)
        db.executemany("INSERT INTO value VALUES(?, ?, ?, ?)", rows)
    db.close(); kinds = Counter(k for _, k, _, _ in rows); found = {f for *_, f in rows if f}; lua = {f for (f,) in c.ask("SELECT DISTINCT f FROM lua")}; empty = {f for (f,) in c.ask("SELECT DISTINCT f FROM lua WHERE owner = '' OR owner LIKE '%?'")}
    out = [f"{len(rows)} values of the game's Lua in {time.time() - start:.1f} s: " + ", ".join(f"{n} {k}" for k, n in kinds.most_common()),
           f"functions of the program in it: {len(found)}; {len(found & lua)} of the {len(lua)} that the database knows, {len(found - lua)} new; {len(found & empty)} of {len(empty)} without a sure table have one now"]
    if m.bad: out.append("changed while it was read, left out: " + ", ".join(f"{n} {k}" for k, n in m.bad.items()))
    if len(m.rows) >= m.most: out.append(f"stopped at {m.most} values, the rest is missing")
    return "\n".join(out + [f"All of it: {text}. Search: find, or the text file."])

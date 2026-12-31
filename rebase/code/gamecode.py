"""The game's code in one database: what calls what, names, objects and their fields, constants, texts, scripts and our notes.

    python gamecode.py find ram                 everything under this word: our names, functions for Lua, classes, texts, scripts, our documents
                                                (what only libraries hold is counted and not shown; --all shows it)
    python gamecode.py show 0x7AB5B0            a function on one page: who calls it, what it uses, readable pseudo-C (--raw: as Ghidra wrote it, --all: without a limit of lines)
    python gamecode.py show ram                 an object: its functions and fields. Also an address of data, a table for Lua, a name printed by any of these commands
    python gamecode.py uses ram+0x34            who reads (r) and writes (w) a field of an object; +0x58 +0x5C: functions that use all of these offsets, of any object
    python gamecode.py uses p368                who uses a parameter of a car (a few functions, like 0x870040, touch all of them)
    python gamecode.py uses 0.08333             who uses a number, an address (0xF2D998), an id (0xA67235D2) or a text ("HandBrake")
    python gamecode.py path 0x8C4840 ram.hit    how one function gets to another
    python gamecode.py grep extraSpeed --in ram  lines of the readable pseudo-C of an object that fit a pattern; without --in of all functions, as Ghidra wrote them
    python gamecode.py live ram.charge 5        the running game: values of an object or a field, with seconds what changes meanwhile (places: live.py)
    python gamecode.py lua                      the running game: writes down everything that its Lua holds (luamap.py); from then on find and show know it
    python gamecode.py build                    makes the database (about 4 min). Fills in Ghidra's project first when functions are missing in it

The database and the pseudo-C are the game's code: they stay in %USERPROFILE%/ghidra/index (DSF_INDEX), never publish them. Our own names are in names.txt; a change there works at once.
"""
import functools, os, re, sqlite3, struct, subprocess, sys, time
from collections import Counter, defaultdict, deque
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path
HERE = Path(__file__).resolve().parent; sys.path[:0] = [str(HERE), str(HERE.parent / "common"), str(HERE.parent / "physics")]
import others, pseudo
from paths import EXE, REBASE, ROOT

FOLDER = Path(os.environ.get("DSF_INDEX") or Path.home() / "ghidra/index"); DB = FOLDER / "dsf.db"; FREE = 0xC2875A; NAMES = Path(os.environ.get("DSF_NAMES") or HERE / "names.txt"); LUA = FOLDER / "lua.db"; GUESSES = HERE / "guesses.txt"
# Other people's libraries in the program, seen in our own database (2026-12-31): the classes of Quazal, Os, MmDk and mg lie between the first two addresses, the functions of the C library, Wwise (CAk...) and what the compiler makes for exceptions from the last one on
LIBRARIES = ((0x5E91C0, 0x609F70, "Lua"), (0x920000, 0xBA0000, "the network, OpenSSL and the menu library"), (0xC28000, 0xDC9000, "the C library, Wwise, exceptions"))
PARAMETERS = 0x2960  # where the parameters p0-p607 begin in the specification of a car
TABLES = """
CREATE TABLE info(k TEXT PRIMARY KEY, v TEXT);
CREATE TABLE function(a INTEGER PRIMARY KEY, size INT, name TEXT, sure INT, object TEXT, code TEXT);  -- sure: 2 certain (Lua, class, import), 1 Ghidra's library names, 0 none
CREATE TABLE piece(a INTEGER PRIMARY KEY, e INT, f INT);
CREATE TABLE call(src INT, dst INT, kind TEXT, n INT);       -- call, jump, pointer, virtual
CREATE TABLE use(f INT, a INT, how TEXT, n INT);             -- data: r, w, a (its address)
CREATE TABLE number(f INT, v REAL, kind TEXT, n INT);        -- f: float, i: whole number of 32 bits
CREATE TABLE field(f INT, owner TEXT, at INT, letter TEXT, how TEXT, n INT, object TEXT);  -- owner: a path as in pseudo.py, object: what that is; '' from the machine code: any object
CREATE TABLE takes(f INT, path TEXT, object TEXT);           -- arguments: what the callers give
CREATE TABLE small(f INTEGER PRIMARY KEY, e TEXT);           -- pseudo.SMALL
CREATE TABLE text(a INTEGER PRIMARY KEY, s TEXT);
CREATE TABLE word(a INTEGER PRIMARY KEY, v INT);             -- data that holds an address: of a text or of a function
CREATE TABLE lua(tab INT, owner TEXT, name TEXT, f INT, object TEXT, at INT, letter TEXT);
CREATE TABLE object(id TEXT PRIMARY KEY, name TEXT, bases TEXT, same TEXT, hint TEXT);  -- id: table of virtual functions in hex, or a path: game+688, =7a8090, dd9868+53c*; same: the id it is most often used as
CREATE TABLE slot(object TEXT, i INT, f INT);
CREATE TABLE hash(v INTEGER PRIMARY KEY, s TEXT);
CREATE TABLE script(path TEXT PRIMARY KEY, package TEXT, s TEXT);
"""
INDEXES = "CREATE INDEX c1 ON call(src); CREATE INDEX c2 ON call(dst); CREATE INDEX u1 ON use(f); CREATE INDEX u2 ON use(a); CREATE INDEX n1 ON number(v); CREATE INDEX n2 ON number(f); CREATE INDEX f1 ON field(at); CREATE INDEX f2 ON field(f); CREATE INDEX f3 ON field(object, at); CREATE INDEX t1 ON takes(f); CREATE INDEX o1 ON function(object); CREATE INDEX s1 ON slot(f); CREATE INDEX l1 ON lua(f); CREATE INDEX w1 ON word(v);"


# --- building: what the machine code uses

@functools.cache
def _exe():
    from exe import Exe; import capstone
    x = Exe(); r = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32); r.detail = True; r.skipdata = True; return x, r


def letter(n, size):
    """How an instruction understands a value in memory"""
    if n[0] == "f": return "f d t"[(size > 4) * 2 + (size > 8) * 2] if n[:2] != "fi" else {2: "w", 8: "q"}.get(size, "i")
    if n[:8] == "cvtsi2ss" or n[:8] == "cvtsi2sd": return "i"
    if size == 4 and n.endswith("ss") or n in ("cvtss2sd", "cvttss2si", "cvtss2si"): return "f"
    if size == 8 and n.endswith("sd"): return "d"
    return {1: "b", 2: "w", 4: "i", 8: "q", 16: "v"}.get(size, "i")


def real(v):
    """A 32-bit number that looks like a float somebody typed, or None"""
    f = struct.unpack("<f", struct.pack("<I", v))[0]
    return float(f"{f:.6g}") if 1e-5 <= abs(f) <= 1e7 and len(f"{abs(f):.7g}".strip("0")) <= 6 else None


def scan(job):
    """[(function, calls, data, numbers, fields)], counters with keys (address, kind), (address, how), (value, kind), (offset, letter, how)"""
    from capstone import x86, CS_AC_WRITE, CS_AC_READ
    x, read = _exe(); out = []; low, high = x.base, max(at + size for at, _, _, size in x.parts.values()); constant = x.parts[".rdata"]
    for f, parts in job:
        calls, data, numbers, fields = Counter(), Counter(), Counter(), Counter(); frame = False
        for a, b in parts:
            for i in read.disasm(x.text[a - x.start:b - x.start], a):
                if not i.id: continue
                n = i.mnemonic
                if n == "mov" and i.op_str == "ebp, esp" or n == "lea" and i.op_str.startswith("ebp, [esp"): frame = True
                for o in i.operands:
                    if o.type == x86.X86_OP_IMM:
                        v = o.imm & 0xFFFFFFFF
                        if n == "call" or n[0] == "j" or n.startswith("loop"):
                            if x.code(v) and (n == "call" or not any(p <= v < q for p, q in parts)): calls[v, "call" if n == "call" else "jump"] += 1
                        elif x.code(v): calls[v, "pointer"] += 1
                        elif low <= v < high: data[v, "a"] += 1
                        elif 0xFFFF < v < 0xFFFF0000 and o.size == 4:
                            numbers[v, "i"] += 1
                            if n in ("mov", "push") and (r := real(v)) is not None: numbers[r, "f"] += 1
                    elif o.type == x86.X86_OP_MEM and not o.mem.segment:
                        d = o.mem.disp & 0xFFFFFFFF; l = letter(n, o.size); how = "a" if n == "lea" else "w" if n in ("fst", "fstp", "fist", "fistp", "fisttp", "fnstcw", "fnstsw") else "r" if n[0] == "f" else "rw" if o.access & CS_AC_WRITE and o.access & CS_AC_READ else "w" if o.access & CS_AC_WRITE else "r"
                        if low <= d < high:
                            if x.code(d): continue
                            for h in how: data[d, h] += 1
                            if l in "fd" and not o.mem.base and not o.mem.index and x.fixed(d) and how == "r": numbers[float(f"{struct.unpack_from('<f' if l == 'f' else '<d', x.data, x.place(d))[0]:.6g}"), "f"] += 1
                        elif o.mem.base and o.mem.base != x86.X86_REG_ESP and (o.mem.base != x86.X86_REG_EBP or not frame) and 0 <= o.mem.disp < 0x20000:
                            for h in how: fields[o.mem.disp, l, h] += 1
        out.append((f, calls, data, numbers, fields))
    return out


def _small(rows): pseudo.SMALL.update(rows)


def study(job):
    """What the pseudo-C tells about objects: [(function, returned type, convention, own object?, calls, fields, tables of virtual functions written into its object)]"""
    out = []
    for f, text in job:
        try: p = pseudo.Page(text).facts()
        except Exception as e: out.append((f, f"! {type(e).__name__} {e}", "", False, [], {}, [])); continue
        made = re.findall(r"\*(?:\([^()]*\))?(?:this|param_1) = (?:\([^()]*\))?&?(?:PTR_\w*?_|vftable_)([0-9a-f]{8});", p.body) if p.self else []
        out.append((f, p.returns, p.convention, p.self is not None, p.calls, dict(p.fields), [int(m, 16) for m in made]))
    return out


def shared(jobs, work, pool, size):
    """Runs work over bundles of jobs in the other processes"""
    return (row for part in pool.map(work, [jobs[i:i + size] for i in range(0, len(jobs), size)]) for row in part)


def fnv(s):
    """The number that Wwise (sound) uses for a name"""
    h = 2166136261
    for c in s.lower().encode("latin1", "ignore"): h = h * 16777619 & 0xFFFFFFFF ^ c
    return h


def objects(facts, slots, sizes, given=()):
    """Which object each function works on {function: id}, which ids are the same object {id: id}, what arguments are {(function, "a1"): id}, base classes {table: table}, and kind(function, path) -> id.
    Certain: a function that stands in one table of virtual functions, or writes such a table into its object. The rest follows from calls: whoever gets `this` from functions of one object is a function of that object, or of the base that the callers have in common.
    Objects without a table are the places that hold a pointer to them; places that give it to the same functions are one object"""
    made, own = {}, {}; writers = Counter(t for fact in facts.values() for t in set(fact[4]) if t in slots); votes = defaultdict(Counter); base = {}
    # A constructor writes the tables of its bases first and its own last, a destructor the other way round
    for f, (returns, _, _, calls, tables) in facts.items():
        if tables := [t for t in tables if t in slots]: made[f] = tables if returns in ("void", "") or any(g == FREE for g, _ in calls) else tables[::-1]
    for f, tables in made.items():
        for a, b in zip(tables, tables[1:]): votes[a][b] += 1
        for g, args in facts[f][3]:
            if g in made and args and args[0] == "this": votes[tables[-1]][made[g][0]] += 1
    for t, c in votes.items():
        for b, _ in c.most_common():
            up = b
            while up in base and up != t: up = base[up]
            if up != t: base[t] = b; break
    @functools.cache
    def chain(i):
        """The object and its bases"""
        out = [i]
        while out[-1] in up: out.append(up[out[-1]])
        return out
    up = {f"{t:x}": f"{b:x}" for t, b in base.items() if len(slots[b]) > 1}  # a table with nothing but a destructor is shared by classes that have nothing in common
    def common(c, part):
        """The most special object that covers this part of the votes, itself or as a base"""
        whole = sum(c.values()); cover = Counter()
        for t, n in c.items():
            for i in chain(t): cover[i] += n
        fits = [i for i, n in cover.items() if n >= part * whole]; return max(fits, key=lambda i: (len(chain(i)), cover[i]), default=None)
    def special(c, part):
        """The object whose bases, with itself, cover this part of the votes"""
        whole = sum(c.values()); got = {t: sum(n for i, n in c.items() if i in chain(t)) for t in c}; t = max(got, key=lambda t: (got[t], len(chain(t)))); return t if got[t] >= part * whole else None
    seats = defaultdict(list)
    for t, rows in slots.items():
        for i, f in enumerate(rows): seats[f].append((len(rows), f"{t:x}", i))
    for f, s in seats.items():
        if len(s) == 1: own[f] = s[0][1]
        elif len({i for _, _, i in s}) == 1 and sizes.get(f, 0) > 24: here = {t for _, t, _ in s}; own[f] = max(here, key=lambda t: (sum(t in chain(o) for o in here), -min(n for n, o, _ in s if o == t)))
    for f, tables in made.items(): own.setdefault(f, f"{tables[0]:x}")
    fixed = own | {f: o for (f, p), o in given if p == "this"}; own = dict(fixed); sure = {k: o for k, o in given if k[1] != "this"}; arguments = dict(sure); same, loose = {}, set(); certain = {f"{t:x}" for t in slots}
    def spot(f, path):
        """Where the pointer comes from, before asking what is there"""
        if path[0] in "=@&" and "+" not in path: return path
        m = re.fullmatch(r"(.+)\+([0-9a-f]+)([*&])", path)
        if not m: return None
        if m[1] == "game": return f"game+{m[2]}"
        i = kind(f, m[1]); return i and f"{i}+{m[2]}{m[3]}"
    def kind(f, path):
        if path is None or path == "game": return path
        if path == "this": return own.get(f)
        if path[0] == "a": return arguments.get((f, path))
        i = spot(f, path); return None if i is None or i in loose else same.get(i, i)
    def groups(on):
        """Places whose pointers go to the same functions hold the same object: {place: the shortest name among them}"""
        lead = {}
        def first(i):
            while lead.get(i, i) != i: i = lead[i]
            return i
        for places in on.values():
            a, *rest = sorted(places)
            for b in rest: lead[first(b)] = first(a)
        members = defaultdict(list)
        for i in set().union(*on.values()): members[first(i)].append(i)
        return {i: min(m, key=lambda t: (t[:4] != "game", t.count("+"), len(t), t)) for m in members.values() for i in m}
    methods = {f for f, (_, c, mine, _, _) in facts.items() if mine and c in ("__thiscall", "__fastcall")}
    for step, most in ((0, 20), (1, 16)):  # first only objects with a table have a voice, and enough of the calls must be theirs; then also places
        for _ in range(most):
            votes, seen, gets, gives, on = (defaultdict(Counter) for _ in range(5)); on = defaultdict(set); calls_of, calls_on, calls_with = Counter(), Counter(), Counter()
            for f, (_, _, _, calls, _) in facts.items():
                for g, args in calls:
                    if isinstance(g, tuple) or g == f or g not in facts: continue
                    mine = facts[g][2]
                    for n, p in enumerate(args):
                        if p is None or n == 0 and mine and g not in methods: continue
                        t = kind(f, p); voice = t and t != "game" and (step or t in certain)
                        if n == 0 and mine:
                            calls_of[g] += 1; o = own.get(g)
                            if voice: votes[g][t] += 1
                            if p == "this":
                                if o: gives[f][o] += 1
                            elif p[0] != "a" and t != "game" and (i := spot(f, p)):
                                calls_on[i] += 1
                                if o in certain: seen[i][o] += 1
                                elif t not in certain and i not in loose: on[g].add(i)
                        else:
                            k = g, f"a{n + (not mine)}"; calls_with[k] += 1
                            if voice: gets[k][t] += 1
            before = own, same, arguments, len(loose); loose = loose | {p for p, c in seen.items() if len(c) > 2 and not special(c, .4)}  # new, malloc: they return anything
            def pick(c, everybody, covered, part): return None if not step and sum(c.values()) < .4 * everybody else covered(c, part)
            known = {i: t for i, c in seen.items() if i not in loose and (t := pick(c, calls_on[i], special, .6)) and (not step or sum(c.values()) >= .4 * calls_on[i])}
            same = {i: t for i, t in (groups({g: s - known.keys() for g, s in on.items() if s - known.keys() and len({t for t in votes[g] if t in certain}) < 2}) if step else {}).items() if t != i} | known
            own = {g: t for g, c in votes.items() if g not in fixed and (t := pick(c, calls_of[g], common, .7))} | fixed; arguments = {k: t for k, c in gets.items() if (t := pick(c, calls_with[k], common, .7))} | sure
            if step: own = {g: t for g, c in gives.items() if g not in votes and (t := special(c, .7))} | own
            if (own, same, arguments, len(loose)) == before: break
    return own, same, arguments, up, kind


def ghidra(*args):
    """Runs ghidra/index.ps1"""
    p = subprocess.run(["pwsh", "-NoProfile", "-File", str(HERE / "ghidra/index.ps1"), *map(str, args)], capture_output=True, text=True, encoding="utf-8", errors="replace")
    if p.returncode: raise OSError(f"index.ps1 {args[0]}: {(p.stdout + p.stderr).strip()[-600:]}")
    return p.stdout


def listed(path):
    """Functions and names from `index.ps1 list`"""
    from exe import pieces
    f, s = {}, {}
    for l in path.read_text(encoding="utf-8").splitlines():
        w = l.split("\t")
        if w[0] == "S": s[int(w[1], 16)] = w[2]
        elif not w[1].startswith("EXTERNAL"): f[int(w[1], 16)] = w[2], w[3], w[6], pieces(w[7])
    return f, s


def records(path):
    """Pseudo-C from `index.ps1 code`"""
    out = {}; s = path.read_text(encoding="utf-8"); p = 0
    while p < len(s): e = s.index("\n", p); a, n = s[p:e].split("\t"); out[int(a, 16)] = s[e + 1:e + 1 + int(n)]; p = e + 2 + int(n)
    return out


def build(project=None, keep=False, say=print):
    """Ghidra's list and pseudo-C, then everything else. project: another folder with the project dsf; keep: use the files of the last run"""
    from exe import Exe
    FOLDER.mkdir(parents=True, exist_ok=True); start = time.time(); x = Exe(); where = ["-Project", project] if project else []; names, code = FOLDER / "functions.tsv", FOLDER / "code.txt"
    def tell(s): say(f"{time.time() - start:5.0f} s  {s}")
    if not keep:
        ghidra("list", names, *where); known, _ = listed(names); missing = x.missing({a: p for a, (_, _, _, p) in known.items() if x.code(a)}); tell(f"Ghidra has {len(known)} functions, {len(missing)} are missing")
        if len(missing) > 200: (FOLDER / "starts.txt").write_text("\n".join(f"{a:08x}" for a in missing)); ghidra("fill", FOLDER / "starts.txt", "parameters", *where); ghidra("list", names, *where); tell("Ghidra's project filled in")
        ghidra("code", code, 6, *where); tell("pseudo-C of all functions")
    known, symbols = listed(names); known = {a: f for a, f in known.items() if x.code(a)}; text = records(code); new = DB.with_suffix(".new"); new.unlink(missing_ok=True); db = sqlite3.connect(new); db.executescript("PRAGMA journal_mode=OFF; PRAGMA synchronous=OFF;" + TABLES)
    sizes = {a: sum(q - p for p, q in f[3]) for a, f in known.items()}; little = {a: e for a, t in text.items() if len(t) < 260 and (e := pseudo.small(t))}; put = lambda t, rows: (rows := list(rows)) and db.executemany(f"INSERT INTO {t} VALUES ({','.join('?' * len(rows[0]))})", rows)
    with ProcessPoolExecutor(6, initializer=_small, initargs=(little,)) as pool:
        facts, fields = {}, {}; bad = Counter()
        for f, returns, convention, mine, calls, fields[f], made in shared(sorted(text.items()), study, pool, 800):
            facts[f] = returns, convention, mine, calls, made
            if returns.startswith("!"): bad[returns] += 1
        tell(f"pseudo-C read, {sum(bad.values())} functions not understood {bad.most_common(3) if bad else ''}"); used = set(); ids = set()
        for f, calls, data, numbers, places in shared([(a, f[3]) for a, f in sorted(known.items())], scan, pool, 800):
            put("call", ((f, to, k, n) for (to, k), n in calls.items() if k != "pointer" or to in known)); put("use", ((f, a, h, n) for (a, h), n in data.items())); used |= {a for a, _ in data}
            put("number", ((f, v, k, n) for (v, k), n in numbers.items())); ids |= {v for v, k in numbers if k == "i"}; put("field", ((f, "", at, l, h, n, None) for (at, l, h), n in places.items()))
    tell("machine code read"); put("piece", ((p, q, a) for a, f in known.items() for p, q in f[3]))
    # texts, addresses in data
    texts = {a: s for a in used if (s := x.string(a, 3))}
    for part in (".rdata", ".data"):
        at, words = x.words(part); rows = []
        for i, w in enumerate(words):
            if w in known: rows.append((at + 4 * i, w))
            elif w > x.end and (s := x.string(w, 3)): texts[w] = s; rows.append((at + 4 * i, w))
        put("word", rows)
    put("text", texts.items())
    # objects
    ours = Names(); slots = x.tables; given = [((f, p), i) for (f, p), o in ours.takes.items() if not re.fullmatch("[0-9a-f]{6,8}", i := ours.object[o]) or int(i, 16) in slots]; own, same, arguments, bases, kind = objects(facts, slots, sizes, given); same |= {f"={f:x}": ours.object[o] for f, o in ours.gives.items() if o != "game"}
    put("small", little.items()); put("takes", ((f, p, o) for (f, p), o in arguments.items()))
    for f, rows in fields.items(): put("field", ((f, o, at, l, h, n, kind(f, o)) for (o, at, l, h), n in rows.items()))
    hints = defaultdict(Counter); lua = []
    for table, rows in x.lua:
        owner = x.lua_owner(table)
        for name, f in rows:
            got = {(k, at, l) for (o, at, l, _) in fields.get(f, ()) if at and o != "game" and (k := kind(f, o))}; one = next(iter(got)) if len({(k, at) for k, at, _ in got}) == 1 else (None, None, ""); lua.append((table, owner, name, f, *one)); about = {k for k, _, _ in got}
            for g, args in facts.get(f, ("", "", 0, (), 0))[3]:
                if args and args[0] and args[0][0] != "a" and (k := kind(f, args[0])) and k != "game": about.add(k)
            for k in about: hints[k][owner.rstrip("?") or name] += 1
    put("lua", lua); put("slot", ((f"{t:x}", i, f) for t, rows in slots.items() for i, f in enumerate(rows)))
    def described(i): name, _, up = x.classes.get(int(i, 16), ("", 0, [])) if re.fullmatch("[0-9a-f]+", i) else ("", 0, []); return i, name, ", ".join(up) or bases.get(i, ""), same.get(i), ", ".join(n for n, _ in hints[i].most_common(4)) if i in hints else None
    put("object", map(described, {f"{t:x}" for t in slots} | set(own.values()) | set(arguments.values()) | set(same) | set(hints)))
    # names of functions
    certain = {f: f"{(o or f'lua{t:x}').rstrip('?')}.{n}" for t, o, n, f, *_ in reversed(lua)} | {f: n for f, n in x.exports.items()}
    for a, (name, source, thunk, _) in known.items():
        sure = 2 if a in certain else 1 if source != "DEFAULT" else 0; n = certain.get(a) or (name if sure else None)
        if thunk and not sure: n, sure = (thunk, 1) if "::" in thunk or not re.fullmatch(r"[0-9a-f]{8}", thunk) else (None, 0)
        db.execute("INSERT INTO function VALUES (?,?,?,?,?,?)", (a, sizes[a], n, sure, own.get(a), text.get(a)))
    # scripts, ids of sounds
    sys.path.insert(0, str(REBASE / "missions")); import luaread
    if not (luaread.scripts.OUT / "lua").exists(): luaread.write()
    seen = {}
    for package, path, _ in luaread.every(): seen.setdefault(path, package)
    put("script", ((path, package, (luaread.scripts.OUT / "lua" / package / path.replace("\\", "/")).read_text(encoding="utf-8")) for path, package in seen.items()))
    said = set(texts.values()) | {m for (s,) in db.execute("SELECT s FROM script") for m in re.findall(r'"([^"\\\n]{2,60})"', s)}; said |= {w for s in said for w in re.findall(r"\w{3,}", s)}
    put("hash", {h: s for s in sorted(said, key=len, reverse=True) if (h := fnv(s)) in ids}.items())
    put("info", {"exe": f"{EXE.stat().st_size} {int(EXE.stat().st_mtime)}", "made": time.strftime("%Y-%m-%d %H:%M"), "functions": len(known)}.items()); db.executescript(INDEXES); db.commit(); db.close(); os.replace(new, DB)
    tell(f"{len(known)} functions, {len(own)} belong to an object, {len(texts)} texts, {len(lua)} functions for Lua, {len(seen)} scripts: {DB} ({DB.stat().st_size >> 20} MB)")


# --- asking

class Names:
    """names.txt"""
    def __init__(self, path=NAMES):
        self.address, self.note, self.object, self.field, self.gives, self.takes, self.place, self.lies = {}, {}, {}, {}, {}, {}, {}, {}  # gives: {function: object it returns}, takes: {(function, "a1"): object}, place: {object: where the running game has it}, lies: {place: object}
        for line in path.read_text(encoding="utf-8").splitlines():
            line, _, note = line.partition(";"); w = line.split("#")[0].split()
            if not w: continue
            if w[0][:2] == "0x":
                a = int(w[0], 16); self.address[a] = w[1]
                if note: self.note[a] = note.strip()
                if "=" in w: self.gives[a] = w[w.index("=") + 1]
                for p, o in (p.split("=") for p in w[2:] if len(p) > 1 and "=" in p): self.takes[a, p] = o
            elif w[1] == "=": self.lies[w[0].lower().replace("+0x", "+") if w[0][:4] == "game" else w[0].replace("+0x", "+")] = w[2]
            elif w[1][0] == "+": self.field[w[0], int(w[1], 16)] = w[2], note.strip()
            else:
                self.object[w[0]] = w[1].lower().removeprefix("0x").replace("+0x", "+")
                if w[2:3] == ["in"]: self.place[w[0]] = w[3]
        self.guess = {int(a, 16): (n, s) for a, n, s in (l.split("\t") for l in GUESSES.read_text(encoding="utf-8").splitlines() if l[:2] == "0x")} if GUESSES.exists() else {}
        import dsflog
        for name, (base, at, about) in dsflog.FIELDS.items(): self.field.setdefault(({"obj": "car", "ctl": "controls"}[base], at), (name, about))
        for n in range(608): self.field["specification", PARAMETERS + 4 * n] = f"p{n}", None  # no remark: shown only when something uses it
        for o in {o for o, _ in self.field} | set(self.gives.values()) | set(self.takes.values()): self.object.setdefault(o, o)


def many(rows, limit, more="more"): return rows[:limit] + ([f"... {len(rows) - limit} {more}"] if len(rows) > limit else [])
def library(a): return next((n for lo, hi, n in LIBRARIES if lo <= a < hi), None)
def wordly(q):
    """A word inside names in the way people write them: ram fits ramTime and AllowRam, not parameter; from 5 letters on it fits anywhere"""
    q = re.escape(q); return re.compile(q if len(q) > 4 else rf"(?<![A-Za-z]){q}(?![a-z])|(?<![A-Z]){q.capitalize()}(?![a-z])|(?<![A-Za-z]){q.upper()}(?![A-Z])|(?<=[a-z]){q.upper()}(?![A-Z])", re.I if len(q) > 4 else 0)


class Code:
    def __init__(self):
        if not DB.exists(): raise OSError(f"There is no database of the game's code. Make it: python {HERE / 'gamecode.py'} build")
        self.db = sqlite3.connect(f"file:{DB.as_posix()}?mode=ro", uri=True, check_same_thread=False); self.n = Names()
        self.ask = lambda s, *a: self.db.execute(s, a).fetchall(); self.one = lambda s, *a: (self.db.execute(s, a).fetchone() or (None,))[0]
        for o, i in self.n.object.items():  # an object without a table: named by one of its functions
            if re.fullmatch("[0-9a-f]+", i) and (k := self.one("SELECT object FROM function WHERE a = ?", int(i, 16))): self.n.object[o] = k
        self.lua = sqlite3.connect(f"file:{LUA.as_posix()}?mode=ro", uri=True, check_same_thread=False) if LUA.exists() else None  # what luamap.py wrote down from the running game
        self.said = others.Others() if others.FILE.exists() else None  # what other people wrote down: others.py
        self.nick = {i: o for o, i in self.n.object.items()}; places = {re.sub(r"^game\+([0-9a-f]+)\*", r"game+\1", re.sub(r"^\w+", lambda m: self.n.object.get(m[0], m[0]), p)): self.n.object[o] for p, o in [(p, o) for o, p in self.n.place.items()] + list(self.n.lies.items())}
        self.same = {i: s for i, s in self.ask("SELECT id, same FROM object WHERE same IS NOT NULL")} | {f"={a:x}": self.n.object[o] for a, o in self.n.gives.items() if o != "game"} | places; pseudo.SMALL.update(self.ask("SELECT f, e FROM small")); self.known = {n.lower(): a for a, n in self.n.address.items()}

    # --- names

    def id(self, i):
        for _ in range(6):
            if i in self.nick: break
            if i in self.same and self.same[i] != i: i = self.same[i]
            elif (m := re.fullmatch(r"(.+)(\+[0-9a-f]+[*&])", i)) and (j := self.id(m[1])) != m[1]: i = j + m[2]  # a field of something that has another name
            else: break
        return i

    @functools.lru_cache(None)
    def object(self, i):
        """A short name of an object"""
        i = self.id(i)
        if i in self.nick or i == "game": return self.nick.get(i, i)
        if m := re.fullmatch(r"(.+)\+([0-9a-f]+)[*&]?", i): return f"{self.object(m[1])}.{self.members(m[1]).get(int(m[2], 16), (m[2],))[0]}"
        return self.one("SELECT name FROM object WHERE id = ?", i) or {"=": "from_", "@": "at_", "&": "g_"}.get(i[0], "C_" if re.fullmatch("[0-9a-f]+", i) else "") + i.lstrip("=@&")

    @functools.lru_cache(None)
    def owner(self, f): return self.n.object.get(o) if (o := self.n.takes.get((f, "this"))) else (i := self.one("SELECT object FROM function WHERE a = ?", f)) and self.id(i)

    @functools.lru_cache(None)
    def function(self, a):
        if a in self.n.address: return self.n.address[a]
        if p := self.path_in_lua(a): return p
        name, sure = (self.ask("SELECT name, sure FROM function WHERE a = ?", a) or [(None, 0)])[0]
        if sure == 2: return re.sub(r"^lua([0-9a-f]{6})(?=\.)", lambda m: self.n.address.get(int(m[1], 16), m[0]), name)
        if i := self.owner(a): s = self.one("SELECT i FROM slot WHERE f = ? AND object = ?", a, i); return f"{self.object(i)}.{f'v{s}' if s is not None else f'{a:x}'}"
        return f"{name}?" if name and "::" in name else name or f"F_{a:x}"

    def at(self, a): return self.one("SELECT f FROM piece WHERE a <= ? AND e > ? ORDER BY a DESC LIMIT 1", a, a)
    def where(self, a):
        """An address as the name of its function and the distance from its beginning"""
        f = self.at(a); return None if f is None else self.function(f) + (f"+{a - f:#x}" if a != f else "")

    def label(self, text, targets=False):
        """The same text with names of functions behind the lines that hold addresses of code. targets: only of what is called or jumped to far away, for assembly"""
        out = []
        for line in text.split("\n"):
            found = re.findall(r"\b(?:0x)?0{0,2}([4-9a-d][0-9a-f]{5})\b", line, re.I) if not targets else re.findall(r"\b(?:call|jmp)\s+0x([0-9a-f]{6})\b", line)
            names = dict.fromkeys(filter(None, (self.where(int(a, 16)) for a in found))); out.append(line + "".join(f"  ; {n}" for n in names if not targets or "+" not in n))
        return "\n".join(out)

    def address(self, what):
        """What the user or a printed name means: an address, or None"""
        w = what.strip().rstrip("?")
        if w.lower() in self.known: return self.known[w.lower()]
        if self.lua and (f := self.lua.execute("SELECT f FROM value WHERE path = ? COLLATE NOCASE AND f IS NOT NULL", (w,)).fetchone()): return f[0]
        if m := re.fullmatch(r"(?:0x|(?:.*[._])?)([0-9a-fA-F]{6,8})(\+0x[0-9a-fA-F]+)?", w): return int(m[1], 16) + int((m[2] or "+0")[1:], 16)
        if (m := re.fullmatch(r"(.+)\.v(\d+)", w)) and (i := self.thing(m[1])): return self.one("SELECT f FROM slot WHERE object = ? AND i = ?", i, int(m[2]))
        return self.one("SELECT a FROM function WHERE name = ? COLLATE NOCASE AND sure > 0", w)

    def thing(self, what):
        """The id of an object from its name, or None"""
        w = what.strip()
        if w == "game": return w
        for o, i in self.n.object.items():
            if o.lower() == w.lower(): return i
        if m := re.fullmatch(r"C_([0-9a-f]+)|from_([0-9a-f]+)|(game)[.+](?:0x)?([0-9a-f]+)", w): w = m[1] or m[2] and "=" + m[2] or f"game+{m[4]}"
        return self.one("SELECT id FROM object WHERE id = ? OR name = ? COLLATE NOCASE", w, w)

    def pieces(self, i): return [i] + [k for k in self.others.get(i, []) if k != i]  # all ids of one object

    @functools.cached_property
    def others(self):
        out = defaultdict(list)
        for k in dict.fromkeys([k for (k,) in self.ask("SELECT id FROM object")] + list(self.same)): out[self.id(k)].append(k)
        return out

    @functools.lru_cache(None)
    def members(self, i):
        """Fields of an object: {offset: (name, remark)}, ours and those that Lua calls by name"""
        names = {at: (n, "Lua") for k in self.pieces(i) for n, at in self.ask("SELECT name, at FROM lua WHERE object = ? AND at IS NOT NULL", k)}
        return names | {at: n for (o, at), n in self.n.field.items() if self.n.object[o] == i}

    @functools.lru_cache(None)
    def layout(self, i):
        """{offset: {(letter, "r" or "w"): functions}} of the fields of an object"""
        out = defaultdict(lambda: defaultdict(set)); ids = self.pieces(i)
        for f, at, l, h in self.ask(f"SELECT f, at, letter, how FROM field WHERE object IN ({','.join('?' * len(ids))})", *ids): out[at][l, h].add(f)
        for (f, p), o in self.n.takes.items():
            if self.n.object[o] == i:
                for at, l, h in self.ask("SELECT at, letter, how FROM field WHERE f = ? AND owner = ?", f, p): out[at][l, h].add(f)
        return out

    def notes(self, *addresses):
        """Lines of our documents and sources that mention one of the addresses"""
        want = re.compile("|".join(f"(?:0x)?0*{a:x}" for a in addresses) + r"\b", re.I); return [f"{p}:{n}: {l.strip()[:220]}" for p, n, l in self.documents() if want.search(l)]

    def elsewhere(self, a, end=None, limit=5):
        """What other people wrote about an address or a function, ready for a page"""
        rows = self.said.about(a, end) if self.said else []; return ["others wrote (their findings; whole: python others.py " + f"{a:#x}):"] + ["  " + others.short(r, a) for r in rows[:limit]] + ([f"  ... {len(rows) - limit} more"] if len(rows) > limit else []) if rows else []

    @staticmethod
    def documents():
        skip = {"out", "target", "lib", "bin", "logs", "hd", "nr", "films", "images", "reference", "__pycache__", "backups", "node_modules", "screenshots"}
        for top in (REBASE, ROOT / "docs", ROOT / ".claude/skills"):
            for folder, sub, files in os.walk(top):
                sub[:] = [d for d in sub if d not in skip and not d.startswith("_")]
                for f in files:
                    if f.endswith((".md", ".rs", ".py", ".cpp", ".h", ".frag", ".vert", ".comp", ".glsl", ".ps1")) and not (f.endswith(".py") and HERE == Path(folder)):
                        p = Path(folder, f); name = p.relative_to(ROOT).as_posix()
                        for n, l in enumerate(p.read_text(encoding="utf-8", errors="ignore").splitlines(), 1): yield name, n, l

    def in_lua(self, *functions):
        """Where the running game's Lua has these functions, the shortest first"""
        return [p for (p,) in self.lua.execute(f"SELECT path FROM value WHERE f IN ({','.join('?' * len(functions))}) ORDER BY LENGTH(path), path", functions)] if self.lua and functions else []

    def path_in_lua(self, f):
        """The one name that the makers gave to a function, or None: several functions with the same code became one in the program"""
        paths = [p for p in self.in_lua(f) if "<" not in p and "[" not in p and "." in p]; return paths[0] if len({p.rpartition(".")[2] for p in paths}) == 1 else None

    def table_in_lua(self, tab):
        """The place in the running game's Lua where most functions of a table of the program are"""
        n = Counter(p.rpartition(".")[0] for p in self.in_lua(*[f for (f,) in self.ask("SELECT f FROM lua WHERE tab = ? LIMIT 400", tab)])); return max(n, key=lambda p: (n[p], -len(p))) if n else None

    # --- answers

    def callers(self, a, limit=12):
        rows = self.ask("SELECT src, kind, SUM(n) FROM call WHERE dst = ? GROUP BY src, kind ORDER BY src", a); return many([f"{self.function(s)}{'' if self.function(s).endswith(f'{s:x}') else f' {s:#x}'}{f' x{n}' if n > 1 else ''}{'' if k == 'call' else f' ({k})'}" for s, k, n in rows], limit)

    def show(self, what, raw=False, all=False, lines=170):
        """One page about a function, an object, a table for Lua or data"""
        import proof
        w = what.strip(); i = self.thing(w); a = None if i else self.address(w)
        if a is None and not i: raise ValueError(f"nothing is called {what!r}; try: find {what}")
        if i or self.one("SELECT 1 FROM slot WHERE object = ?", f"{a:x}"):
            obj = self.id(i or f"{a:x}")
            return proof.annotated(self.show_object(obj), NAMES, self.object(obj))
        f = self.at(a)
        if f is None: return proof.annotated(self.show_data(a), NAMES, self.n.address.get(a), a)
        p = pseudo.Page(self.one("SELECT code FROM function WHERE a = ?", f) or "", View(self, f)); size = self.one("SELECT size FROM function WHERE a = ?", f); name = self.function(f); note = self.n.note.get(f)
        out = [f"{f:#x} {name} {p.head()}, {size} bytes" + (f", object {self.object(o)}" if (o := self.owner(f)) else "") + (f" - {note}" if note else "") + (f"  [asked for +{a - f:#x}]" if a != f else "")]
        out[0] = proof.annotated(out[0], NAMES, self.n.address.get(f), f)
        if (g := self.n.guess.get(f)) and f not in self.n.address: out.append(f"a guess, not checked: {g[0]} - {g[1]}")
        if got := self.callers(f): out.append("called by: " + ", ".join(got))
        if got := [f"{self.object(o)}.v{s}" for o, s in self.ask("SELECT object, i FROM slot WHERE f = ?", f)]: out.append("in tables: " + ", ".join(many(got, 6)))
        if got := [f"{o or hex(t)}.{n}" for t, o, n in self.ask("SELECT tab, owner, name FROM lua WHERE f = ?", f)]: out.append("Lua: " + ", ".join(got))
        if got := self.in_lua(f): out.append("in the running game's Lua: " + ", ".join(many(got, 6)))
        if got := self.notes(f): out += ["documents:"] + ["  " + l for l in many([l for l in got if "names.txt" not in l], 5)]
        out += self.elsewhere(f, f + size)
        body = self.one("SELECT code FROM function WHERE a = ?", f).split("\n") if raw else p.tidy(); starts = []
        for g in dict.fromkeys(int(m, 16) for m in re.findall(r"\bg_([0-9a-f]{6,8})\b", "\n".join(body))):
            if v := self.value(g): starts.append(f"g_{g:x} {v}")
        if starts: out.append("at the start: " + ", ".join(many(starts, 14)))
        if self.said and (got := [f"{g:#x}" + (f" {self.function(g)}" if g in self.n.address else "") for g in self.said.known([g for (g,) in self.ask("SELECT DISTINCT dst FROM call WHERE src = ? AND dst != ?", f, f)])]): out.append("others also wrote about what it calls: " + ", ".join(many(got, 14)))
        if p.warnings: out.append("Ghidra warns: " + "; ".join(sorted(set(p.warnings)))[:300])
        return "\n".join(out + ["---"] + (body if all else many(body, lines, "lines (--all)")))

    @functools.cached_property
    def exe(self): from exe import Exe; return Exe()

    def value(self, a):
        """What the file holds at an address of data: = 0.5, = 7 or a text; "" when it is empty"""
        w = self.exe.word(a)
        if not w: return ""
        s = self.exe.string(a, 4); r = struct.unpack("<f", struct.pack("<I", w))[0]; return f'= "{s[:60]}"' if s else f"= {r:.6g}" if 1e-5 <= abs(r) <= 1e7 else f"= {w}" if w < 0x10000 else f"= {w:#x}"

    def show_data(self, a):
        rows = self.ask("SELECT f, GROUP_CONCAT(how, ''), SUM(n) FROM use WHERE a = ? GROUP BY f", a); name = self.n.address.get(a, f"g_{a:x}"); out = [f"{a:#x} {name} {self.value(a)}" + (f" - {self.n.note[a]}" if a in self.n.note else "")]
        if got := self.ask("SELECT owner, name, f FROM lua WHERE tab = ?", a): return "\n".join(out + [f"functions for Lua, {self.table_in_lua(a) or got[0][0] or 'no name'}:"] + [f"  {n} {f:#x}" for _, n, f in got])
        if t := self.ask("SELECT a, v FROM word WHERE v = ? LIMIT 20", a): out.append("address stored in data at: " + ", ".join(f"{p:#x}" for p, _ in t))
        for h, about in (("w", "written by"), ("r", "read by"), ("a", "address taken by")):
            if got := [self.function(f) for f, how, _ in rows if h in how]: out.append(f"{about} ({len(got)}): " + ", ".join(many(got, 25)))
        return "\n".join(out + (["documents:"] + ["  " + l for l in many(n, 6)] if (n := self.notes(a)) else []) + self.elsewhere(a))

    def bases(self, i):
        out = [i]
        while (b := self.one("SELECT bases FROM object WHERE id = ?", out[-1])) and re.fullmatch("[0-9a-f]{6,8}", b) and b not in out: out.append(b)
        return out

    def hint(self, i, texts=4):
        """What an object may be: the names Lua has for it, and texts that its functions use"""
        ids = self.pieces(i); marks = ",".join("?" * len(ids)); lua = [h for (h,) in self.ask(f"SELECT hint FROM object WHERE id IN ({marks}) AND hint IS NOT NULL", *ids)]
        said = self.ask(f"SELECT DISTINCT s FROM function JOIN use ON f = function.a JOIN text ON text.a = use.a WHERE object IN ({marks}) AND LENGTH(s) BETWEEN 5 AND 60 AND s NOT LIKE '% %' LIMIT 60", *ids) if texts else []
        return ("Lua: " + ", ".join(dict.fromkeys(", ".join(lua).split(", ")[:6])) if lua else "") + ("; " if lua and said else "") + ("texts: " + ", ".join(f'"{s}"' for (s,) in said[:texts]) if said else "")

    def show_object(self, i):
        rows = self.ask("SELECT i, f FROM slot WHERE object = ? ORDER BY i", i); ids = self.pieces(i); bases = [self.object(b) for b in self.bases(i)[1:]] or [self.one("SELECT bases FROM object WHERE id = ?", i)]; heirs = [self.object(h) for (h,) in self.ask("SELECT id FROM object WHERE bases = ?", i)]; places = [k for k in ids[1:] if k not in ("game",)]
        out = [f"object {self.object(i)}" + (f", table of virtual functions 0x{i}" if rows else "") + (f", bases: {', '.join(bases)}" if bases[0] else "") + (f", base of: {', '.join(many(heirs, 8))}" if heirs else "")]
        if places: out.append("kept in: " + ", ".join(many([self.object(k.rstrip("*&").rpartition("+")[0]) + "+0x" + k.rstrip("*&").rpartition("+")[2] if "+" in k else f"what {self.function(int(k[1:], 16))} returns" if k[0] == "=" else f"g_{k[1:]}" for k in places], 12)))
        if got := i != "game" and self.hint(i, 10): out.append(got)
        if rows: out += self.elsewhere(int(i, 16), limit=3)
        table = {f for _, f in rows}; marks = ",".join("?" * len(ids)); others = [f for (f,) in self.ask(f"SELECT a FROM function WHERE object IN ({marks}) ORDER BY a", *ids) if f not in table]; others += [f for f, p in self.n.takes if p == "this" and self.owner(f) == i and f not in table and f not in others]
        def called(f): n = self.function(f); return f"{f:#x}" + (f" {n}" if not n.endswith(f"{f:x}") and not re.search(r"\.v\d+$", n) else "")
        if rows: out.append("virtual: " + ", ".join(many([f"v{k} {called(f)}" for k, f in rows], 60)))
        if others: out.append(f"others ({len(others)}): " + ", ".join(many([called(f) for f in others], 80)))
        fields = self.layout(i); named = self.members(i); out.append("fields (how many functions read and write):" if fields or named else "no fields known")
        rows = []
        for at in sorted(set(fields) | {at for at, (_, note) in named.items() if note is not None}):
            kinds = fields.get(at, {}); letters = "".join(sorted({l for l, _ in kinds}, key=lambda l: ("fdpwbqitv".index(l), l))); held = self.id(f"{i}+{at:x}*" if i != "game" else f"game+{at:x}"); name, note = named.get(at, ("", "")); note = "" if note == "Lua" else note
            r, w = (sorted(set().union(*(v for (_, h), v in kinds.items() if h == x))) for x in "rw"); known = "" if held.startswith(f"{i}+") and held not in self.nick else self.object(held)
            if i == "game":
                about = self.hint(held); ids_ = self.pieces(held); size = self.one(f"SELECT COUNT(*) FROM function WHERE object IN ({','.join('?' * len(ids_))})", *ids_)
                if about or known or len(r) + size >= 20: rows.append((at, at, f"used by {len(r)}, has {size} functions" + (f": {known}" if known else "") + (f"  {about}" if about else "")))
                continue
            line = f"{letters:<3} {name}".ljust(24) + f" r{len(r)} w{len(w)}" + (f"  written by {', '.join(many([self.function(f).removeprefix(self.object(i) + '.') for f in w], 4))}" if w else "") + (f"  -> {known}" if known else "") + (f"  {note}" if note else "")
            if rows and rows[-1][2] == line and not name: rows[-1] = rows[-1][0], at, line
            else: rows.append((at, at, line))
        return "\n".join(many(out + [f"  +{a:#05x}{f'..{b:#05x}' if b != a else ''} {t}" for a, b, t in rows], 240, "fields"))

    def uses(self, *what):
        """Functions that use a field, a number, an address or a text; several things: functions that use all of them"""
        found = []; about = []
        for w in what:
            w = w.strip()
            if m := re.fullmatch(r"(.*)\+0x([0-9a-fA-F]+)", w):
                at = int(m[2], 16); got = defaultdict(set)
                if m[1] and not (i := self.thing(m[1])): raise ValueError(f"no object is called {m[1]!r}")
                if m[1]: kinds = self.layout(self.id(i)).get(at, {}); [got[f].add(h) for (l, h), fs in kinds.items() for f in fs]
                else: [got[f].add(h) for f, h in self.ask("SELECT f, how FROM field WHERE at = ? AND owner = ''", at)]
            elif (m := re.fullmatch(r"p(\d{1,3})", w)) and int(m[1]) < 608:  # a parameter of a car, in whatever the function takes for its specification
                got = defaultdict(set); [got[f].add(h) for f, h in self.ask("SELECT f, how FROM field WHERE at = ? AND owner = ''", PARAMETERS + 4 * int(m[1]))]
            elif m := re.fullmatch(r"([A-Za-z_]\w*)\.([A-Za-z_]\w*)", w) if self.address(w) is None else None:  # ram.charge
                i = self.thing(m[1]); at = next((at for at, (n, _) in self.members(self.id(i)).items() if n.lower() == m[2].lower()), None) if i else None
                if at is None: raise ValueError(f"no field is called {w!r}")
                return self.uses(f"{m[1]}+{at:#x}", *[x for x in what if x.strip() != w])
            else:
                got = defaultdict(set)
                try: v = int(w, 0) if re.match(r"-?(0x|\d+$)", w) else float(w)
                except ValueError: v = None
                if v is None and (a := self.address(w)): v = a
                if v is None:
                    texts = self.ask("SELECT a, s FROM text WHERE s LIKE ? ORDER BY LENGTH(s) LIMIT 40", f"%{w.strip(chr(34))}%"); about += many([f'{a:#x} "{s[:90]}": ' + (", ".join(self.holders(a, 4)) or "-") for a, s in texts], 25)
                    for a, _ in texts: [got[f].add("a") for (f,) in self.ask("SELECT f FROM use WHERE a = ?", a)]
                elif isinstance(v, float): [got[f].add(f"{x:g}") for f, x in self.ask("SELECT f, v FROM number WHERE kind = 'f' AND v BETWEEN ? AND ?", *sorted((v - abs(v) * 2e-5, v + abs(v) * 2e-5)))]
                else:
                    [got[f].add("number") for (f,) in self.ask("SELECT f FROM number WHERE kind = 'i' AND v = ?", v)]; [got[f].add("number") for (f,) in self.ask("SELECT f FROM number WHERE kind = 'f' AND v = ?", v) if abs(v) < 65536]
                    [got[f].add(h) for f, h in self.ask("SELECT f, how FROM use WHERE a = ?", v)]; [got[f].add(k) for f, k in self.ask("SELECT src, kind FROM call WHERE dst = ?", v)]
                    if s := self.one("SELECT s FROM hash WHERE v = ?", v): about.append(f'{v:#x} is the sound id of "{s}"')
            found.append(got)
        both = sorted(set.intersection(*map(set, found))); out = about + [f"{len(both)} functions use {' and '.join(what)}"]
        groups = defaultdict(list)
        for f in both: groups[self.owner(f)].append(f"{self.function(f)}" + ("" if self.function(f).endswith(f"{f:x}") else f" {f:#x}") + " " + "/".join("".join(sorted(g[f], key=lambda h: (len(h), h))) for g in found))
        for o, rows in sorted(groups.items(), key=lambda g: (g[0] is None, -len(g[1]))): out.append(f"  {self.object(o) if o else 'others'}: " + ", ".join(many(rows, 12 if o else 60)))
        return "\n".join(many(out, 70, "objects"))

    def holders(self, a, limit): return many([self.function(f) for (f,) in self.ask("SELECT DISTINCT f FROM use WHERE a = ?", a)] + [f"data {p:#x}" for (p,) in self.ask("SELECT a FROM word WHERE v = ?", a)], limit)

    def path(self, a, b):
        """The shortest way from one function to another through calls; virtual functions count as called by the functions of their object"""
        x, y = self.address(a), self.address(b); x, y = x and self.at(x), y and self.at(y)
        if not x or not y: raise ValueError("both ends must be functions")
        back = defaultdict(list)
        for s, d, k in self.db.execute("SELECT src, dst, kind FROM call"): back[d].append((s, k))
        for f, o in self.db.execute("SELECT f, object FROM slot"): back[f].append((o, "in the table of"))
        for t, f in self.db.execute("SELECT a, f FROM use WHERE how = 'a'"): back[f"{t:x}"].append((f, "takes the table"))
        came = {y: None}; todo = deque([y])
        while todo and x not in came:
            d = todo.popleft()
            for s, k in back.get(d, ()):
                if s not in came: came[s] = d, k; todo.append(s)
        if x not in came: return f"{self.function(x)} does not lead to {self.function(y)} by calls that are visible in the code"
        out = [f"{x:#x} {self.function(x)}"]; at = x
        while came[at]: at, k = came[at]; out.append(f"  {k}: " + (f"{at:#x} {self.function(at)}" if isinstance(at, int) else self.object(at)))
        return "\n".join(out)

    def grep(self, pattern, inside=None, limit=60):
        """A pattern in the pseudo-C: in the readable form of the functions of one object, or in the raw form of all"""
        want = re.compile(pattern); out, last = [], []  # last: what libraries hold
        if inside:
            i = self.thing(inside)
            if not i: raise ValueError(f"no object is called {inside!r}")
            ids = self.pieces(self.id(i))
            for f, text in self.ask("SELECT a, code FROM function WHERE object IN (%s) AND code IS NOT NULL ORDER BY a" % ",".join("?" * len(ids)), *ids): out += [f"{self.function(f)}: {l.strip()[:200]}" for l in pseudo.Page(text, View(self, f)).tidy() if want.search(l)]
        else:
            for f, text in self.db.execute("SELECT a, code FROM function WHERE code IS NOT NULL ORDER BY a"):
                if want.search(text): (last if library(f) else out).extend(f"{self.function(f)}: {l.strip()[:200]}" for l in text.split("\n") if want.search(l))
        return "\n".join(many(out + last, limit, "lines")) or "Nothing."

    def find(self, *words, libraries=False):
        """Everything under a word. What only other people's libraries hold is counted and not shown"""
        want = [wordly(w) for w in words]; fits = lambda s: all(w.search(s) for w in want); like = "%" + words[0].replace("_", r"\_") + "%"; out = []
        def part(title, rows, limit):
            if rows: out.append(f"{title} ({len(rows)}):"); out.extend("  " + r for r in many(rows, limit))
        def own(rows, functions):
            """Without the rows whose functions all lie in libraries"""
            kept = rows if libraries else [r for r in rows if not (f := functions(r)) or not all(map(library, f))]; hidden[0] += len(rows) - len(kept); return kept
        hidden = [0]; users = lambda a: [f for (f,) in self.ask("SELECT DISTINCT f FROM use WHERE a = ?", a)] + [f for (w,) in self.ask("SELECT a FROM word WHERE v = ?", a) for (f,) in self.ask("SELECT DISTINCT f FROM use WHERE a = ?", w)]
        def methods(i): f = [f for (f,) in self.ask("SELECT f FROM slot WHERE object = ?", i)]; return f if sum(library(x) is None for x in f) * 2 >= len(f) else [x for x in f if library(x)]  # small functions that do nothing are shared by all classes
        part("ours", [f"{a:#x} {n}" + (f" - {self.n.note[a]}" if a in self.n.note else "") for a, n in self.n.address.items() if fits(n + " " + self.n.note.get(a, ""))] + [f"object {o} ({i})" for o, i in self.n.object.items() if fits(o)] + [f"field {o}+{at:#x} {n}" for (o, at), (n, note) in self.n.field.items() if note is not None and fits(n + " " + note)], 25)
        part("guesses of small agents (guesses.txt), one in five is wrong", [f"{a:#x} {n} - {s}" for a, (n, s) in self.n.guess.items() if a not in self.n.address and fits(f"{n} {s}")], 10)
        tables = defaultdict(list)
        for t, o, n, f in self.ask("SELECT tab, owner, name, f FROM lua"):
            if fits(f"{o} {n}"): tables[t, o].append(f"{n} {f:#x}")
        part("functions for Lua", [f"{t:#x} {o or 'no name'}: " + ", ".join(many(r, 14)) for (t, o), r in tables.items()], 14)
        if self.lua: part("the running game's Lua, as it was written down last (lua.txt beside the database)", [f"{p} {k} {s[:110]}" for p, k, s in self.lua.execute("SELECT path, kind, said FROM value WHERE path LIKE ? ESCAPE '\\' OR said LIKE ? ESCAPE '\\' ORDER BY LENGTH(path), path", (like, like)) if fits(f"{p} {s}")], 20)
        part("objects", [f"{self.object(i)}" + (f" 0x{i}" if re.fullmatch('[0-9a-f]+', i) else "") + (f" - Lua: {h}" if h else "") for i, n, h in own([r for r in self.ask("SELECT id, name, hint FROM object WHERE name LIKE ? OR hint LIKE ?", like, like) if fits(f"{r[1]} {r[2]}")], lambda r: methods(r[0]))], 14)
        part("texts in the program", [f'{a:#x} "{s[:100]}": ' + (", ".join(self.holders(a, 3)) or "-") for a, s in own([r for r in self.ask("SELECT a, s FROM text WHERE s LIKE ? ESCAPE '\\' ORDER BY LENGTH(s)", like) if fits(r[1])], lambda r: users(r[0]))], 22)
        part("library functions (names from Ghidra, some of them wrong)", [f"{a:#x} {n}" for a, n in own(self.ask("SELECT a, name FROM function WHERE sure = 1 AND name LIKE ? ESCAPE '\\'", like), lambda r: [r[0]]) if fits(n)], 8)
        rows = []
        for path, package, s in self.ask("SELECT path, package, s FROM script WHERE s LIKE ? ESCAPE '\\' OR path LIKE ? ESCAPE '\\'", like, like):
            lines = [(n, l) for n, l in enumerate(s.split("\n"), 1) if fits(l)]
            if lines or fits(path): made = [f"{n}: {l.strip()[:90]}" for n, l in lines if "function" in l]; rows.append((-10 * fits(path) - len(lines), f"{package}/{path.replace(chr(92), '/')} {len(lines)} lines" + (f" | {' | '.join(made[:2])}" if made else "")))
        part("scripts, in rebase/missions/out/lua", [r for _, r in sorted(rows)], 14)
        part("our documents", [f"{p}:{n}: {l.strip()[:170]}" for p, n, l in self.documents() if p.endswith(".md") and fits(l)], 14)
        if self.said: part("what others wrote (others.py: their findings, not checked by us)", [others.short(r, size=240) for r in self.said.words(fits, words[0])], 14)
        if hidden[0]: out.append(f"{hidden[0]} more only in other people's libraries (--all, libraries=true)")
        return "\n".join(out) or "Nothing."


class View:
    """Names for one page of pseudo-C (pseudo.Page)"""
    def __init__(self, code, f):
        self.c, self.f, self.own = code, f, code.owner(f); self.kinds = defaultdict(set)
        for at, l in code.ask("SELECT at, letter FROM field WHERE f = ? AND owner = ''", f): self.kinds[at].add(l)

    def kind(self, path):
        c = self.c
        if path is None or path == "game": return path
        if path == "this": return self.own
        if o := c.n.takes.get((self.f, path)): return c.n.object[o]
        if path[0] == "a": return c.id(o) if (o := c.one("SELECT object FROM takes WHERE f = ? AND path = ?", self.f, path)) else None
        if m := re.fullmatch(r"(.+)\+([0-9a-f]+)([*&])", path):
            if m[1] == "game": return c.id(f"game+{m[2]}")
            base = self.kind(m[1]); return base and c.id(f"{base}+{m[2]}{m[3]}")
        return c.id(path)

    def field(self, path, at, letter):
        if path == "game": o = f"game+{at:x}"; return self.c.nick.get(o) or f"game.{at:x}"
        o = self.kind(path); named = o and self.c.members(o).get(at)
        if named: return "." + named[0]
        if letter == "i" and self.kinds.get(at) and self.kinds[at] <= {"f", "d"}: return f".f{at:x}"
        return None

    def function(self, a): return self.c.function(a)
    def data(self, a, taken):
        if a in self.c.n.address: return "&" * taken + self.c.n.address[a]
        if taken and (s := self.c.one("SELECT s FROM text WHERE a = ?", a)): return f'"{s}"'
        return self.c.object(f"{a:x}") if self.c.one("SELECT 1 FROM slot WHERE object = ?", f"{a:x}") else "&" * taken + f"g_{a:x}"

    def number(self, s):
        v = int(s, 16)
        if name := self.c.one("SELECT s FROM hash WHERE v = ?", v): return f'{s}"{name}"'
        return f"{r:g}" if v > 0x3A000000 and (r := real(v)) is not None else s

    def virtual(self, owner, path, i):
        o = self.kind(path); f = o and self.c.one("SELECT f FROM slot WHERE object = ? AND i = ?", o, i); return f"{owner}.{self.c.n.address[f].rsplit('.', 1)[-1]}" if f in self.c.n.address else f"{owner}.v{i}"


_last = None
def code():
    """The database, opened anew when it or names.txt has changed. For the MCP servers"""
    global _last; when = tuple(p.stat().st_mtime if p.exists() else 0 for p in (DB, NAMES, LUA, GUESSES, others.FILE))
    if not _last or _last[0] != when: _last = when, Code()
    return _last[1]


def label(text, targets=False):
    """Code.label, or the text as it is when there is no database"""
    try: return code().label(text, targets)
    except OSError: return text


def live(place, seconds=0):
    import live as l; g = l.running(); return g.watch(place, float(seconds)) if float(seconds) else g.show(place)


def main(a):
    flags = {x for x in a if x in ("--raw", "--all")}; inside = a[a.index("--in") + 1] if "--in" in a else None; a = [x for x in a if x not in flags and x != "--in" and x != inside]
    if a[:1] == ["build"]: build(a[a.index("--project") + 1] if "--project" in a else None, "--keep" in a); return
    if a == ["lua"]: import live as l, luamap; print(luamap.write(l.running())); return
    if len(a) < 2: sys.exit(__doc__)
    c = Code(); what, rest = a[0], a[1:]
    print({"find": lambda: c.find(*rest, libraries="--all" in flags), "show": lambda: "\n\n".join(c.show(x, "--raw" in flags, "--all" in flags) for x in rest), "uses": lambda: c.uses(*rest), "path": lambda: c.path(*rest), "grep": lambda: c.grep(rest[0], inside), "live": lambda: live(*rest)}.get(what, lambda: sys.exit(__doc__))())


if __name__ == "__main__":
    try: main(sys.argv[1:])
    except (ValueError, OSError) as e: sys.exit(f"Error: {e}")

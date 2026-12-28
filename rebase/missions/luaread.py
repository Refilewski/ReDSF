"""The game's Lua 5.1 bytecode back into readable Lua. The text is Ubisoft's: it stays in out/, never publish it.

    python luaread.py                       every script as Lua into out/lua/<package>/<path>, to search with grep
    python luaread.py ramability            scripts whose path contains the word, on the screen
    python luaread.py ramability -f 152     only the function that begins at this line of the source
    python luaread.py --check               every script: text -> lua32.exe -> bytecode, compared with the original

The bytecode has kept the names of variables and the numbers of lines. What cannot be turned into Lua is written as a list of instructions, marked "not decompiled".
"""
import re, struct, subprocess, sys
from concurrent.futures import ProcessPoolExecutor
from dataclasses import dataclass, replace
from pathlib import Path

import scripts

OPS = "MOVE LOADK LOADBOOL LOADNIL GETUPVAL GETGLOBAL GETTABLE SETGLOBAL SETUPVAL SETTABLE NEWTABLE SELF ADD SUB MUL DIV MOD POW UNM NOT LEN CONCAT JMP EQ LT LE TEST TESTSET CALL TAILCALL RETURN FORLOOP FORPREP TFORLOOP SETLIST CLOSE CLOSURE VARARG".split()
KEYWORDS = set("and break do else elseif end false for function if in local nil not or repeat return then true until while".split())
SIGNS = {"ADD": ("+", 5), "SUB": ("-", 5), "MUL": ("*", 6), "DIV": ("/", 6), "MOD": ("%", 6), "POW": ("^", 8)}
TESTS = ("EQ", "LT", "LE", "TEST", "TESTSET"); LEAF = 9
VALUES = set("MOVE LOADK LOADBOOL LOADNIL GETUPVAL GETGLOBAL GETTABLE SETTABLE NEWTABLE SETLIST SELF UNM NOT LEN CONCAT CALL CLOSURE VARARG".split()) | set(SIGNS)
sys.setrecursionlimit(20000)


class Lost(Exception): """The shape of the code is not one that this reader knows"""


@dataclass
class Proto:
    line: int; params: int; dots: int; code: list; k: list; inner: list; lines: list; locals: list; ups: list; text: list = None


def read(b):
    """The main function of a script"""
    at = 12; number = "<f" if b[10] == 4 else "<d"
    def take(f):
        nonlocal at; v = struct.unpack_from(f, b, at)[0]; at += struct.calcsize(f); return v
    def text():
        nonlocal at; n = take("<I"); at += n; return b[at - n:at - 1] if n else None
    def constant(): t = take("B"); return None if t == 0 else bool(take("B")) if t == 1 else take(number) if t == 3 else text()
    def one():
        nonlocal at; text(); line = take("<I"); take("<I"); _, params, dots, _ = struct.unpack_from("4B", b, at); at += 4
        code = [take("<I") for _ in range(take("<I"))]; k = [constant() for _ in range(take("<I"))]; inner = [one() for _ in range(take("<I"))]; lines = [take("<I") for _ in range(take("<I"))]
        names = [(text().decode("latin1"), take("<I"), take("<I")) for _ in range(take("<I"))]; return Proto(line, params, dots, code, k, inner, lines, names, [text().decode("latin1") for _ in range(take("<I"))])
    return one()


def split(w): return OPS[w & 63], w >> 6 & 255, w >> 23, w >> 14 & 511, w >> 14, (w >> 14) - 131071  # name, A, B, C, Bx, sBx


def number(v):
    if v != v: return "0/0", 6
    if v in (float("inf"), -float("inf")): return ("1/0" if v > 0 else "-1/0"), 6
    s = str(int(v)) if v == int(v) and abs(v) < 1e7 else next(s for p in range(1, 18) if struct.pack("<f", float(s := f"{v:.{p}g}")) == struct.pack("<f", v))
    return s, 7 if v < 0 else LEAF


def quoted(s):
    esc = {34: '\\"', 92: "\\\\", 10: "\\n", 13: "\\r", 9: "\\t"}; out = ""
    for i, c in enumerate(s): out += esc.get(c) or (chr(c) if 32 <= c < 127 or c >= 160 else f"\\{c:03d}")
    return f'"{out}"'


@dataclass
class E:
    """An expression. rank: how strongly it binds; many: a call or ... that gives several values; part: which of them (from 1); own: what it is made of"""
    s: str; rank: int = LEAF; many: bool = False; part: int = 0; at: int = 0; table: list = None; own: tuple = ("",); method: str = None; prefix: bool = True
    def __call__(self, least): return self.s if self.rank >= least else f"({self.s})"
    @property
    def alone(self): return self.s if self.prefix else f"({self.s})"  # before a dot or a call
    @property
    def single(self): return f"({self.s})" if self.own[0] == "one" else self.s  # one value of a call at the end of a list


def word(s): return isinstance(s, bytes) and re.fullmatch(rb"[A-Za-z_]\w*", s) and s.decode() not in KEYWORDS
def value(s, rank=LEAF, *own): return E(s, rank, own=own or ("",), prefix=False)
def binary(a, sign, rank, b): return value(f"{a(rank + (sign in ('^', '..')))} {sign} {b(rank + (sign not in ('^', '..', 'and', 'or')))}", rank)
def compare(a, sign, b): return value(f"{a} {sign} {b}", 3, sign, a, b)
def opposite(e): return compare(e.own[1], {"==": "~=", "~=": "=="}[e.own[0]], e.own[2]) if e.own[0] in ("==", "~=") else e.own[1] if e.own[0] == "not" else value("not " + e(7), 7, "not", e)


@dataclass
class Jump: """Goes to `to` when the truth of `e` is `when`; otherwise on to `next`. reg: where the tested value stays"""; e: E; to: int; when: bool; next: int; reg: int = None


def join(x, y):
    """Two tests that follow each other as one"""
    if x.to == y.to: same = x.when == y.when; sign = y.when
    elif x.to == y.next: same = x.when != y.when; sign = not y.when
    else: return None
    return Jump(binary(x.e if same else opposite(x.e), *(("or", 1) if sign else ("and", 2)), y.e), y.to, y.when, y.next)


def reduce(tests):
    """A chain of tests as one test, or None. The last one leaves the chain when it is false"""
    no, yes = tests[-1].to, tests[-1].next; i = 0
    tests = [Jump(opposite(t.e), t.to, not t.when, t.next) if t.to in (no, yes) and t.when == (t.to == no) else t for t in tests]
    while i + 1 < len(tests):
        j = None if any(t.to == tests[i].next for t in tests[:i]) else join(tests[i], tests[i + 1])
        if j: tests[i:i + 2] = [j]; i = max(i - 1, 0)
        else: i += 1
    return tests[0] if len(tests) == 1 else None


class Function:
    def __init__(self, p):
        self.p = p; self.c = [split(w) for w in p.code]; self.end = len(self.c) - 1; live = []; self.starts = {}; self.names = {}; self.back = {}
        for name, a, b in p.locals:  # the register of a variable is the number of variables that live at its start
            live = [x for x in live if x[1] >= a]; r = len(live); live.append((a, b)); self.starts.setdefault(a, []).append((name, r, a, b)); self.names.setdefault(r, []).append((a, b, name))
        for i, (op, *_, s) in enumerate(self.c):
            if op == "JMP" and s < 0: self.back.setdefault(i + 1 + s, []).append(i)
        self.R = {}; self.many = []; self.pure = 0; self.hold = None  # values in registers, a = b, c = d in progress, only values allowed, register of the value in progress

    def local(self, r, pc): return next((n for a, b, n in self.names.get(r, ()) if a <= pc < b), None)
    def begins(self, r, pc): return next((v[0] for v in self.starts.get(pc, ()) if v[1] == r), "_")  # also of an empty loop
    def target(self, i): return i + 1 + self.c[i][5]
    def plain_jump(self, i): return 0 <= i < len(self.c) and self.c[i][0] == "JMP" and (i == 0 or self.c[i - 1][0] not in (*TESTS, "TFORLOOP"))
    def close(self, i):
        while self.c[i][0] == "CLOSE": i += 1
        return i

    @staticmethod
    def body(p):
        """The lines of a function"""
        if p.text is None:
            try: p.text = Function(p).block(0, len(p.code) - 1, frozenset(), None)
            except (Lost, KeyError, IndexError, TypeError, AttributeError) as e: p.text = [f"-- not decompiled: {type(e).__name__} {e}"] + ["-- " + l for l in listing(p)]
        return p.text

    # --- registers and values

    def copy(self): return {r: replace(e, table=e.table and list(e.table) if e.table is not None else None) for r, e in self.R.items()}

    def get(self, r, pc):
        if n := self.local(r, pc): return E(n)
        if r in self.R: return self.R.pop(r)
        if pc <= len(self.many) + (self.c[0][0] == "RETURN"): return value("nil")  # at the start registers are nil and Lua leaves out LOADNIL
        raise Lost(f"register {r} is empty at {pc}")

    def rk(self, x, pc): return self.get(x, pc) if x < 256 else self.constant(self.p.k[x - 256])

    @staticmethod
    def constant(k): return value({None: "nil", True: "true", False: "false"}[k]) if k is None or isinstance(k, bool) else value(quoted(k), LEAF, "text", k) if isinstance(k, bytes) else value(*number(k))

    def key(self, x, pc): e = self.rk(x, pc); return "." + e.own[1].decode() if e.own[0] == "text" and word(e.own[1]) else f"[{e.s}]"

    def put(self, r, e, pc, out):
        """A value into a register: an assignment when a variable lives there, otherwise it waits for its use"""
        n = self.local(r, pc) if r != self.hold else None
        if n: self.store(n, e, out)
        else: e.at = pc; self.R[r] = e

    def store(self, name, e, out):
        """name = value. Values that still wait: a, b = x, y, which Lua stores from the last to the first"""
        if self.pure: raise Lost("a statement in a value")
        self.many.append((name, e))
        if self.R: return
        many = self.many[::-1]; self.many = []; values = [e for _, e in many if e.part < 2]
        if len(many) > 1: out += (", ".join(n for n, _ in many) + " = " + ", ".join(e.s for e in values)).split("\n"); return
        if e.own[0] == "function" and re.fullmatch(r"[A-Za-z_]\w*(\.[A-Za-z_]\w*)*", name):
            _, p, names, args = e.own
            if names[:1] == ["self"] and "." in name: name = ":".join(name.rsplit(".", 1)); args = args[4:].lstrip(", ")
            out += [f"function {name}({args}) -- line {p.line}", *("  " + l for l in self.body(p)), "end"]
        else: out += f"{name} = {e.s}".split("\n")

    def several(self, a, n, pc):
        """n values from register a on; n < 0: up to an open call or ..."""
        out = []; r = a
        while n < 0 or r < a + n:
            e = self.get(r, pc); r += 1
            if e.part < 2: out.append(e)
            if n < 0 and e.many: return [x.s for x in out]
        return [x.s for x in out[:-1]] + [x.single for x in out[-1:]]

    # --- shape

    def after(self, p, hi, same): return same if p == hi else frozenset({self.target(p)}) if self.plain_jump(p) else frozenset()  # what also means p: Lua leads a jump to a jump straight to its end
    def exits(self, p, hi, same): return {p} | self.after(p, hi, same) | ({self.target(p)} if self.plain_jump(p) else set())

    def block(self, lo, hi, same, leave, skip=None):
        """Instructions lo..hi-1 as lines. same: targets that mean the same as hi; leave: where `break` goes; skip: the last instruction of a loop that begins at lo and is already open, or "declared" when the variables that start at lo are written already"""
        out = []; pc = lo; last = hi
        while last > lo and self.c[last - 1][0] == "CLOSE": last -= 1
        while True:
            new = [] if pc == lo and skip == "declared" else [v for v in self.starts.get(pc, ()) if v[0][0] != "(" and (pc < hi or v[3] == pc)]
            if pc == 0: new = new[self.p.params + (self.p.dots & 1):]; self.R |= {v[1]: value("nil") for v in new}
            if new := [v for v in new if v[1] in self.R]:
                end = max(v[3] for v in new); inner = []; self.declare(new, out if end >= last else inner)
                if end < last: out += ["do", *("  " + l for l in inner + self.block(pc, end, frozenset(), leave, "declared")), "end"]; pc = self.close(end); skip = None if pc > lo else "declared"; continue
            if pc >= hi: break
            loops = [i for i in self.back.get(pc, ()) if i < hi] if pc > lo or not isinstance(skip, int) else [i for i in self.back[pc] if i < skip and self.plain_jump(i)]
            pc = self.loop(pc, max(loops), out, hi, same) if loops else self.step(pc, hi, same, leave, out)
        if self.many: raise Lost("values left")
        return out

    def declare(self, new, out):
        names = [v[0] for v in new]; e = [self.R.pop(v[1]) for v in new]
        if len(new) == 1 and e[0].own[0] == "function" and (names[0] in e[0].own[1].ups or not any(names[0].encode() in q.k for q in flat(e[0].own[1]))):
            _, p, _, args = e[0].own; out += [f"local function {names[0]}({args}) -- line {p.line}", *("  " + l for l in self.body(p)), "end"]; return
        if all(x.s == "nil" for x in e): out.append("local " + ", ".join(names)); return
        while len(e) > 1 and e[-1].s == "nil" and not e[-2].many and e[-2].own[0] != "one": e.pop()
        out += ("local " + ", ".join(names) + " = " + ", ".join(x.s for x in e if x.part < 2)).split("\n")

    def loop(self, pc, last, out, hi, same):
        inside = lambda lines: ["  " + l for l in lines]; exits = self.exits(last + 1, hi, same)
        if self.plain_jump(last):
            try: j = self.condition(pc, last)
            except Lost: j = None
            if j and j.to in exits: out += [f"while {j.e.s} do", *inside(self.block(j.next, last, frozenset({pc}), exits)), "end"]
            else: self.R = {}; out += ["while true do", *inside(self.block(pc, last, frozenset({pc}), exits, last)), "end"]
            return last + 1
        for i in range(last - 1, pc - 1, -1):  # repeat: the condition can have several tests, the body ends before the first of them
            if self.c[i][0] in TESTS:
                try:
                    self.R = {}; self.many = []; body = self.block(pc, i, frozenset(), exits, last); j = self.condition(i, last + 1)
                    if j.next == last + 1 and j.to == pc: out += ["repeat", *inside(body), f"until {j.e.s}"]; return last + 1
                except Lost: pass
        raise Lost("repeat")

    def test(self, pc):
        """One test and the jump behind it"""
        op, a, b, c, *_ = self.c[pc]; to = self.target(pc + 1)
        if op in ("TEST", "TESTSET"): return Jump(self.get(a if op == "TEST" else b, pc), to, bool(c), pc + 2, a)
        free = lambda x: x < 256 and not self.local(x, pc); swap = op != "EQ" and (b >= 256 > c or free(b) and free(c) and b > c)
        left = self.rk(b, pc)(4); right = self.rk(c, pc)(4); sign = {"EQ": "==", "LT": "<", "LE": "<="}[op]
        return Jump(compare(right, sign.replace("<", ">"), left) if swap else compare(left, sign, right), to, bool(a), pc + 2)

    def region(self, pc, hi):
        """The value that begins with the test at pc: its end, its register and the place of `LOADBOOL r 0 1, LOADBOOL r 1 0` (false and true without a value) or None"""
        end = pc + 2; p = pc; exits = []; is_pair = lambda i: self.c[i][0] == "LOADBOOL" and self.c[i][3]
        while p < end:
            op, a, b, c, *_ = self.c[p]
            if p > pc and p in self.starts: return None
            if op in TESTS:
                t = self.target(p + 1); exits.append((t, op, a, p)); end = max(end, t + 2 if is_pair(t) else t + 1 if self.c[t][0] == "LOADBOOL" and is_pair(t - 1) else t); p += 2
                if t <= p - 2: return None
            elif op == "JMP" and is_pair(self.target(p) - 1): end = max(end, self.target(p) + 1); p += 1
            elif op in VALUES and not (op == "CALL" and c == 1) or op == "JMP" and is_pair(p + 1) and self.target(p) == p + 3: p += 1
            else: return None
            if end > hi: return None
        pair = end - 2 if end - 2 > pc and is_pair(end - 2) else None; last = [(op, a, self.local(a, p)) for t, op, a, p in exits if t == end]
        regs = {self.c[pair][1]} if pair is not None else {a for op, a, n in last if op == "TESTSET" or op == "TEST" and not n}
        if len(regs) > 1 and pair is None and (set := {a for op, a, _ in last if op == "TESTSET"}) and exits[-1][3] + 2 == end and self.local(min(set), pc): regs = set; last = [x for x in last if x[0] != "TEST"]  # x = a and b or x: nothing to do for the last x
        return (end, *regs, pair) if len(regs) == 1 and all(op in ("TEST", "TESTSET") and a in regs for op, a, _ in last) else None

    def value(self, pc, hi, out):
        """`a and b or c` as a value into its register. Returns where the code goes on, or None when this is something else"""
        if not (found := self.region(pc, hi)): return None
        end, reg, pair = found; stop = end if pair is None else pair - 1 if self.plain_jump(pair - 1) else pair; keep = self.copy(), self.hold; tests = []; p = pc; self.pure += 1; self.hold = reg
        try:
            while p < stop:
                if pair is not None and self.c[p][0] == "JMP" and self.target(p) == pair + 1: tests.append(Jump(value("true"), pair + 1, True, p + 1)); p += 1; continue  # a and true or b
                if self.c[p][0] not in TESTS: p = self.step(p, stop, frozenset(), None, []); continue
                inner = self.region(p, stop) if p > pc else None
                if inner and inner[0] < end and (q := self.value(p, stop, [])) is not None: p = q; continue
                tests.append(self.test(p)); p += 2
            if stop == pair: t = tests.pop(); e = t.e if t.when else opposite(t.e)
            else: e = E(self.local(reg, pc)) if tests[-1].next == stop else self.R.pop(reg)
            for i, t in enumerate(tests):  # false and true by name
                yes = t.when if t.to == end and t.reg == reg else t.to == pair + 1 if pair is not None and t.to in (pair, pair + 1) else None
                if yes is not None: tests[i] = Jump(t.e if t.when == yes else opposite(t.e), "yes" if yes else "no", yes, t.next)
            j = reduce(tests + [Jump(e, "no", False, "yes")])
            if j is None: raise Lost("and, or")
        except (Lost, KeyError, IndexError): self.R, self.hold = keep; self.pure -= 1; return None
        self.hold = keep[1]; self.pure -= 1; self.put(reg, E(j.e.s, j.e.rank, own=j.e.own, prefix=j.e.prefix), pc, out); return end

    def condition(self, pc, hi):
        """The tests from pc on that belong together (and, or), with the values they need, as one jump that is taken when they are false"""
        chain = []; states = []; p = pc; self.pure += 1; held = self.hold; self.hold = None
        try:
            while p < hi - 1:
                if p > pc and any(v[1] in self.R for v in self.starts.get(p, ())) or p != pc and p in self.back: break
                if self.c[p][0] not in TESTS:
                    if self.c[p][0] not in VALUES: break
                    p = self.step(p, hi, frozenset(), None, [])
                elif (q := self.value(p, hi, [])) is not None: p = q
                else: chain.append(self.test(p)); states.append(self.copy()); p += 2
        except (Lost, KeyError, IndexError): pass
        finally: self.pure -= 1; self.hold = held
        for n in range(len(chain), 0, -1):
            if j := reduce(chain[:n]): self.R = states[n - 1]; return j
        raise Lost(f"no test at {pc}")

    def choice(self, pc, hi, same, leave, out):
        """A test: a value made with and, or - or an if"""
        if (after := self.value(pc, hi, out)) is not None: return after
        if self.pure and self.target(pc + 1) == pc + 2: self.test(pc); return pc + 2  # a and nil or b is b
        if self.pure: raise Lost("a test in a value")
        j = self.condition(pc, hi); keep = self.copy(); places = [j.to] if j.next <= j.to < hi else [hi] if j.to == hi or j.to in same else []; lost = None
        for to in places + [p for p in range(j.next, hi) if self.plain_jump(p) and self.target(p) == j.to]:
            try: text = []; after = self.branch(j, to, hi, same, leave, text); out += text; return after
            except Lost as e: lost = lost or e; self.R = keep; keep = self.copy(); self.many = []
        raise lost or Lost(f"jump from {pc} to {j.to}, end {hi}")

    def branch(self, j, to, hi, same, leave, out):
        """if ... then j.next..to else to..other end"""
        end, other = to, None
        if to - 1 >= j.next and self.plain_jump(to - 1):
            t = self.target(to - 1); f = hi if t in same else t
            if to <= f <= hi and not (leave and t in leave and t not in same and t != hi): end, other = to - 1, f
        out.append(f"if {j.e.s} then"); out += ["  " + l for l in self.block(j.next, end, self.after(end, hi, same), leave)]
        if other is None: out.append("end"); return to
        rest = self.block(to, other, self.after(other, hi, same), leave)
        if rest and rest[0].startswith("if ") and rest[-1] == "end" and "end" not in rest[1:-1]: out += ["else" + rest[0], *rest[1:]]
        else: out += ["else", *("  " + l for l in rest), "end"]
        return other

    # --- one instruction, or a whole statement that begins with it. Returns where to go on

    def step(self, pc, hi, same, leave, out):
        op, a, b, c, bx, s = self.c[pc]; k = self.p.k; name = lambda: k[bx].decode("latin1")
        if self.many and op not in ("MOVE", "SETGLOBAL", "SETUPVAL", "SETTABLE", "GETUPVAL"): raise Lost("values left")
        if op in TESTS: return self.choice(pc, hi, same, leave, out)
        if op == "MOVE": self.put(a, self.get(b, pc), pc, out)
        elif op == "LOADK": self.put(a, self.constant(k[bx]), pc, out)
        elif op == "LOADBOOL" and not c: self.put(a, value("true" if b else "false"), pc, out)
        elif op == "LOADNIL":
            for r in range(a, b + 1): self.put(r, value("nil"), pc, out)
        elif op == "GETUPVAL": self.put(a, E(self.p.ups[b]), pc, out)
        elif op == "GETGLOBAL": self.put(a, E(name()), pc, out)
        elif op == "GETTABLE": key = self.key(c, pc); self.put(a, E(self.get(b, pc).alone + key), pc, out)
        elif op == "SETGLOBAL": self.store(name(), self.get(a, pc), out)
        elif op == "SETUPVAL": self.store(self.p.ups[b], self.get(a, pc), out)
        elif op == "SETTABLE":
            e = self.rk(c, pc); key = self.key(b, pc); t = self.R.get(a) if not self.local(a, pc) else None
            if t and t.table is not None: t.table.append((pc, f"{key.lstrip('.')} = {e.s}", None)); self.constructor(t)
            else: self.store(self.get(a, pc).alone + key, e, out)
        elif op == "NEWTABLE": self.R[a] = value("{}"); self.R[a].table = []; self.R[a].at = pc; return self.fill(a, pc + 1, hi, out)
        elif op == "SELF": m = self.key(c, pc); self.R[a] = E(self.get(b, pc).alone, method=m[1:] if m[0] == "." else None); self.R[a + 1] = E("self")
        elif op in SIGNS: y = self.rk(c, pc); self.put(a, binary(self.rk(b, pc), *SIGNS[op], y), pc, out)
        elif op == "NOT": e = self.get(b, pc); self.put(a, value("not " + e(7), 7, "not", e), pc, out)
        elif op in ("UNM", "LEN"): self.put(a, value({"UNM": "-", "LEN": "#"}[op] + self.get(b, pc)(7), 7), pc, out)
        elif op == "CONCAT": e = [self.get(r, pc) for r in range(b, c + 1)]; self.put(a, value(" .. ".join([x(5) for x in e[:-1]] + [e[-1](4)]), 4), pc, out)
        elif op in ("CALL", "TAILCALL"):
            f = self.get(a, pc); args = self.several(a + 1, b - 1, pc) if b != 1 else []; text = f"{f.alone}:{f.method}({', '.join(args[1:])})" if f.method else f"{f.alone}({', '.join(args)})"
            if op == "TAILCALL": self.leave(f"return {text}", pc + 2, hi, out); return pc + 2
            if c == 1:
                if self.pure: raise Lost("a call in a value")
                if self.R: self.R[max(self.R)].s += ", " + text; return pc + 1  # local a = b, c(): more values than names
                out += text.split("\n") if text[0] != "(" else ("do " + text + " end").split("\n")
            elif c == 2: self.put(a, E(text, own=("one",)), pc, out)
            else: self.R |= {a + i: E(text, many=True, part=i + 1 if c else 0, at=pc) for i in range(c - 1 if c else 1)}
        elif op == "RETURN": self.leave(("return " + ", ".join(self.several(a, b - 1, pc) if b != 1 else [])).rstrip(), pc + 1, hi, out)
        elif op == "VARARG":
            if b == 2: self.put(a, value("...", LEAF, "one"), pc, out)
            else: self.R |= {a + i: E("...", many=True, part=i + 1 if b else 0, at=pc, prefix=False) for i in range(b - 1 if b else 1)}
        elif op == "CLOSURE":
            p = self.p.inner[bx]; names = [n for n, x, _ in p.locals if x == 0][:p.params]; args = ", ".join(names + ["..."] * bool(p.dots & 2))
            self.put(a, value("\n".join([f"function({args}) -- line {p.line}", *("  " + l for l in self.body(p)), "end"]), LEAF, "function", p, names, args), pc, out); return pc + 1 + len(p.ups)
        elif op == "FORPREP":
            t = self.target(pc); first, limit, by = (self.R.pop(a + i).s for i in range(3)); n = self.begins(a + 3, pc + 1)
            out += [f"for {n} = {first}, {limit}" + (f", {by}" if by != "1" else "") + " do", *("  " + l for l in self.block(pc + 1, t, frozenset(), self.exits(t + 1, hi, same), "declared")), "end"]; return t + 1
        elif op == "JMP":
            t = self.target(pc)
            if self.c[t][0] == "TFORLOOP" and self.target(t + 1) == pc + 1:
                r, n = self.c[t][1], self.c[t][3]; e = [x for x in (self.R.pop(r + i) for i in range(3)) if x.part < 2]
                while len(e) > 1 and e[-1].s == "nil" and e[-2].own[0] != "one": e.pop()
                out += [f"for {', '.join(self.begins(r + 3 + i, pc + 1) for i in range(n))} in {', '.join(x.s for x in e)} do", *("  " + l for l in self.block(pc + 1, t, frozenset(), self.exits(t + 2, hi, same), "declared")), "end"]; return t + 2
            if (not leave or t not in leave) and pc < t and (t <= hi or t in same) and not self.pure: t = min(t, hi) if t > pc else hi; out += ["if false then", *("  " + l for l in self.block(pc + 1, t, self.after(t, hi, same), leave)), "end"]; return t
            if not leave or t not in leave: raise Lost(f"jump from {pc} to {t}, end {hi}")
            self.leave("break", pc + 1, hi, out)
        elif op != "CLOSE": raise Lost(op)
        return pc + 1

    def leave(self, s, after, hi, out):
        if self.pure: raise Lost("a statement in a value")
        out += s.split("\n") if self.close(after) >= hi else ["do", *("  " + l for l in s.split("\n")), "end"]

    # --- tables

    def constructor(self, e):
        items = [s for _, s, _ in e.table]
        if e.table and e.table[-1][2]: items[-1] = e.table[-1][2]
        one = "{ " + ", ".join(items) + " }"; e.s = one if len(one) < 140 and "\n" not in one else "{\n" + "\n".join("  " + l for l in ",\n".join(items).split("\n")) + "\n}"

    def fill(self, a, p, hi, out):
        """Everything that fills {...} in register a: values with keys at once, the others by SETLIST"""
        t = self.R[a]; self.pure += 1; hold = self.hold; self.hold = None
        try:
            while p < hi and not any(v[1] == a for v in self.starts.get(p, ())):
                op, x, y, z, *_ = self.c[p]
                if op == "SETLIST" and x == a:
                    if z == 0: raise Lost("long list")
                    r = a + 1
                    while not y or r <= a + y:
                        e = self.get(r, p); r += 1
                        if e.part < 2: t.table.append((e.at, e.s, e.single if y else None))
                        if not y and e.many: break
                    t.table.sort(key=lambda i: i[0]); self.constructor(t); p += 1
                elif op == "SETTABLE" and x == a or any(r > a for r in self.R) or self.fills(a, p, hi): p = self.step(p, hi, frozenset(), None, out)
                else: break
        finally: self.pure -= 1; self.hold = hold
        return p

    def fills(self, a, pc, hi):
        """Does the code from here on still put something into the table in register a before it is used?"""
        skip = 0
        for op, x, y, z, bx, _ in self.c[pc:hi]:
            if skip: skip -= 1; continue
            if op == "CLOSURE": skip = len(self.p.inner[bx].ups)  # not instructions, but what the function takes from here
            if op in ("SETTABLE", "SETLIST") and x <= a: return x == a
            if op in ("MOVE", "GETTABLE", "SELF", "LEN", "UNM", "NOT", "TESTSET") and y == a or op in ("CALL", "TAILCALL", "RETURN", "SETGLOBAL", "SETUPVAL", "TEST", "FORPREP") and x <= a: return False
            if (op in SIGNS or op in ("SETTABLE", "CONCAT", "EQ", "LT", "LE")) and a in (y, z) or op in ("MOVE", "LOADK", "GETGLOBAL", "GETUPVAL", "GETTABLE", "NEWTABLE", "CLOSURE") and x <= a: return False
        return False


def listing(p):
    """The instructions themselves"""
    out = []; ups = p.ups or [f"up{i}" for i in range(256)]; lines = p.lines or [0] * len(p.code)
    for i, w in enumerate(p.code):
        op, a, b, c, bx, s = split(w); rk = lambda x: repr(p.k[x - 256]) if x >= 256 else f"r{x}"
        out.append(f"{i} [{lines[i]}] {op} r{a} " + (repr(p.k[bx]) if op in ("LOADK", "GETGLOBAL", "SETGLOBAL") else f"-> {i + 1 + s}" if op in ("JMP", "FORPREP", "FORLOOP") else ups[b] if op in ("GETUPVAL", "SETUPVAL") else f"function {bx}" if op == "CLOSURE" else f"{rk(b)} {rk(c)}" if op in ("GETTABLE", "SETTABLE", "SELF", "EQ", "LT", "LE", *SIGNS) else f"{b} {c}"))
    return out


def text(code): """A script as Lua"""; return "\n".join(Function.body(read(code))) + "\n"


def every():
    """[(package, path of the source, bytecode)]"""
    scripts.unpack(); root = scripts.OUT / "bytecode"
    for l in (root / "index.tsv").read_text(encoding="latin-1").splitlines(): p, path, n = l.split("\t"); yield p, path, (root / p / f"{n}.luac").read_bytes()


def flat(p): yield p; yield from (x for q in p.inner for x in flat(q))


def write():
    """All scripts as files in out/lua"""
    all = [(scripts.OUT / "lua" / p / path.replace("\\", "/"), code) for p, path, code in every()]
    with ProcessPoolExecutor(6) as pool:
        for (f, _), s in zip(all, pool.map(text, [c for _, c in all], chunksize=40)): f.parent.mkdir(parents=True, exist_ok=True); f.write_text(s, encoding="utf-8", newline="\n")
    return len(all)


def check():
    """Text -> bytecode again through lua32.exe, which counts in float32 like the game: [(path, line, old, new)] of the functions that differ, and the number of all"""
    import tempfile
    all = list(every()); bad = []; total = 0; form = lambda p: (p.code, list(map(repr, p.k)))
    with tempfile.TemporaryDirectory() as d, ProcessPoolExecutor(6) as pool:
        d = Path(d)
        for i, s in enumerate(pool.map(text, [c for *_, c in all], chunksize=40)): (d / f"{i}.lua").write_text(s, encoding="latin-1", newline="\n")
        (d / "do.lua").write_text("for i = 0, tonumber(arg[1]) - 1 do local f, e = loadfile(i .. '.lua'); local o = io.open(i .. '.out', 'wb'); if f then o:write(string.dump(f)) else o:write('!', e) end; o:close() end")
        subprocess.run([scripts.OUT / "lua32.exe", "do.lua", str(len(all))], cwd=d, check=True)
        for i, (package, path, code) in enumerate(all):
            new = (d / f"{i}.out").read_bytes(); old = list(flat(read(code))); total += len(old)
            other = list(flat(read(new))) if new[:1] != b"!" else [new[1:200].decode("latin1")]
            path = f"{package}: {path}"; bad += [(path, a.line, a, b) for a, b in zip(old, other) if form(a) != form(b)] if len(old) == len(other) else [(path, a.line, a, other[0] if len(other) == 1 else "another number of functions") for a in old]
    return bad, total


if __name__ == "__main__":
    a = sys.argv[1:]
    if not a: print(f"{write()} scripts in {scripts.OUT / 'lua'}"); sys.exit()
    if a == ["--check"]:
        bad, total = check(); lost = sum("not decompiled" in Function.body(o)[0] for *_, o, _ in bad if Function.body(o))
        for path, line, _, new in bad[:30]: print(f"{path}:{line}" + (f": {new}" if isinstance(new, str) else ""))
        print(f"functions {total}, the same bytecode {total - len(bad)} ({100 - 100 * len(bad) / total:.1f} %), not decompiled {lost}"); sys.exit(len(bad) / total > 0.02)
    want = a[0].lower(); line = int(a[a.index("-f") + 1]) if "-f" in a else None; done = set()
    for package, path, code in every():
        if want not in path.lower() or (path, code) in done: continue  # the same path may be another version in another package
        done.add((path, code)); print(f"-- {package}: {path}")
        print(text(code) if line is None else "\n".join(l for p in flat(read(code)) if p.line == line for l in Function.body(p)))

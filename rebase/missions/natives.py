"""What the game's scripts want from the engine: global names read in the bytecode that no script makes.

    python natives.py            # out/natives.tsv: uses, name, known from lua-api.tsv?
"""
import struct
from collections import Counter, defaultdict

import scripts
from paths import REBASE

LIST = scripts.OUT / "natives.tsv"
API = REBASE / "lib/driversf-forza/research/lua-api.tsv"
LUA = set("""assert collectgarbage dofile error _G getfenv getmetatable ipairs load loadfile loadstring module next
pairs pcall print rawequal rawget rawset require select setfenv setmetatable tonumber tostring type unpack xpcall
_VERSION coroutine debug io math os package string table newproxy gcinfo arg""".split())
MOVE, LOADK, GETGLOBAL, GETTABLE, SETGLOBAL, SELF, CALL = 0, 1, 5, 6, 7, 11, 28
JUMPS = {22, 23, 24, 25, 26, 27, 31, 32, 33}


class Reader:
    def __init__(self, code):
        self.b, self.p = code, 12
        self.num = "<f" if code[10] == 4 else "<d"

    def take(self, fmt):
        v = struct.unpack_from(fmt, self.b, self.p)
        self.p += struct.calcsize(fmt)
        return v[0] if len(v) == 1 else v

    def string(self):
        n = self.take("<I")
        s = self.b[self.p : self.p + max(n - 1, 0)].decode("latin-1")
        self.p += n
        return s if n else None

    def function(self):
        """A list of (instructions, constants) for a function and the functions inside it"""
        self.string(); self.take("<II"); self.take("<4B")
        code = struct.unpack_from(f"<{(n := self.take('<I'))}I", self.b, self.p); self.p += 4 * n
        ks = []
        for _ in range(self.take("<I")):
            t = self.take("<B")
            ks.append(None if t == 0 else bool(self.take("<B")) if t == 1 else self.take(self.num) if t == 3 else self.string())
        out = [(code, ks)]
        for _ in range(self.take("<I")):
            out += self.function()
        n = self.take("<I"); self.p += 4 * n
        for _ in range(self.take("<I")):
            self.string(); self.take("<II")
        for _ in range(self.take("<I")):
            self.string()
        return out


def scan(code):
    """(read: Counter[name or name.field], made, made through _G, modules)"""
    reads, sets, forced, modules = Counter(), set(), set(), set()
    for ins, ks in Reader(code).function():
        reg = {}
        for w in ins:
            op, a, c, b, bx = w & 63, w >> 6 & 255, w >> 14 & 511, w >> 23, w >> 14
            def key(x):
                v = ("k", ks[x - 256]) if x >= 256 else reg.get(x)
                return v[1] if v and v[0] == "k" and isinstance(v[1], str) else None
            if op == GETGLOBAL:
                reg[a] = ("g", ks[bx]); reads[ks[bx]] += 1
            elif op == LOADK:
                reg[a] = ("k", ks[bx])
            elif op == MOVE:
                reg[a] = reg.get(b)
            elif op == SETGLOBAL:
                sets.add(ks[bx])
            elif op in (GETTABLE, SELF):
                src = reg.get(b)
                reg[a] = None
                if src and src[0] == "g" and key(c):
                    full = src[1] + "." + key(c)
                    reads[full] += 1
                    if src[1] == "_G":
                        reads[key(c)] += 1
                        reg[a] = ("g", key(c))
            elif op == CALL:
                if reg.get(a) == ("g", "module") and (m := reg.get(a + 1)) and m[0] == "k":
                    modules.add(m[1])
                for r in [r for r in reg if r >= a]:
                    del reg[r]
            elif op in JUMPS:
                reg = {}
            else:
                reg[a] = None
            if op == 9 and (s := reg.get(a)) and s == ("g", "_G") and key(b):
                forced.add(key(b))
    return reads, sets, forced, modules


def documented():
    lib = defaultdict(set)
    for line in API.read_text(encoding="utf-8-sig").splitlines()[1:]:
        kind, library, name, *_ = line.split("\t") + [""] * 3
        lib[library].add(name if kind != "library" else None)
    return lib


def main():
    files, sets, own = [], set(), defaultdict(set)
    for p in scripts.packages():
        for path, code in scripts.read_package(p):
            r, s, forced, m = scan(code)
            files.append((r, m))
            # A name set in a file with module("x") belongs to the module x, unless it was written through _G.
            sets |= forced
            sets |= {x.split(".")[0] for x in m}
            for x in m or [None]:
                own[x] |= s
    sets |= own[None]
    reads = Counter()
    for r, m in files:
        local = set().union(*(own[x] for x in m)) if m else set()
        for n, c in r.items():
            if n.split(".")[0] not in local:
                reads[n] += c
    native = {n for n in reads if "." not in n and n not in sets and n not in LUA}
    doc = documented()
    rows = [(reads[n], n, "yes" if n.split(".")[0] in doc and (n.partition(".")[2] or None) in doc[n.split(".")[0]] else "")
            for n in reads if n.split(".")[0] in native]
    rows.sort(key=lambda r: (r[1].split(".")[0].lower(), r[1]))
    LIST.write_text("uses\tname\tdescribed\n" + "\n".join("\t".join(map(str, r)) for r in rows), encoding="utf-8")
    libs = {n.split(".")[0] for _, n, _ in rows if "." in n}
    print("global names from the engine:", len(native), "| libraries among them:", len(libs), "| fields:", sum("." in r[1] for r in rows),
          "| fields described:", sum("." in r[1] and r[2] == "yes" for r in rows))
    for l in sorted(libs, key=lambda l: -reads[l]):
        print(f"{l}:{sum(r[1].startswith(l + '.') for r in rows)}", end="  ")
    print("\nwithout fields:", *sorted(native - libs))


if __name__ == "__main__":
    main()

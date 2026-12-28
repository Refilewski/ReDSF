"""What Driver.exe tells about itself without running it: sections, texts, tables of functions for Lua, classes and functions that Ghidra has missed.

Used by gamecode.py. Everything here is read from the file; what is a guess is called so.
"""
import bisect, ctypes, functools, re, struct, sys
from pathlib import Path
import capstone, pefile
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "common"))
from paths import EXE

NAME = re.compile(rb"[A-Za-z_]\w*\Z")
# instructions that a compiler does not put into a game: where they appear, the bytes are not code
STRANGE = set("in out insb insd outsb outsd hlt cli sti les lds arpl bound daa das aaa aas aam aad into iretd iret retf lcall ljmp salc xlatb cmc icebp sldt str lldt ltr verr verw sgdt sidt lgdt lidt smsw lmsw clts invd wbinvd sysenter sysexit popal pushal popaw pushaw push.fs .byte".split())
FILL = (b"\x8d\xa4\x24\0\0\0\0", b"\x8d\x9b\0\0\0\0", b"\x8d\x64\x24\0", b"\x8d\x49\0", b"\x8b\xff", b"\x90", b"\xcc")  # between loops and functions


class Exe:
    def __init__(self, path=EXE):
        self.data = Path(path).read_bytes(); pe = pefile.PE(data=self.data, fast_load=True); self.base = pe.OPTIONAL_HEADER.ImageBase
        self.parts = {s.Name.rstrip(b"\0").decode(): (self.base + s.VirtualAddress, s.PointerToRawData, min(s.SizeOfRawData, max(s.Misc_VirtualSize, 1)), s.Misc_VirtualSize) for s in pe.sections}
        self.start, at, size, _ = self.parts[".text"]; self.text = self.data[at:at + size]; self.end = self.start + size
        pe.parse_data_directories([pefile.DIRECTORY_ENTRY["IMAGE_DIRECTORY_ENTRY_IMPORT"], pefile.DIRECTORY_ENTRY["IMAGE_DIRECTORY_ENTRY_EXPORT"]])
        self.imports = {i.address: f"{d.dll.decode().rsplit('.', 1)[0]}.{(i.name or b'%d' % (i.ordinal or 0)).decode()}" for d in pe.DIRECTORY_ENTRY_IMPORT for i in d.imports}
        self.exports = {self.base + e.address: plain(e.name.decode()) for e in getattr(pe, "DIRECTORY_ENTRY_EXPORT", None).symbols if e.name}

    def code(self, a): return self.start <= a < self.end
    def place(self, a):
        """Address -> position in the file, or None: outside the file, or a variable without a first value"""
        return next((raw + a - at for at, raw, size, _ in self.parts.values() if at <= a < at + size), None)
    def fixed(self, a): at, _, size, _ = self.parts[".rdata"]; return at <= a < at + size
    def word(self, a): p = self.place(a); return struct.unpack_from("<I", self.data, p)[0] if p is not None and p + 4 <= len(self.data) else None
    def words(self, part): at, raw, size, _ = self.parts[part]; return at, struct.unpack_from(f"<{size // 4}I", self.data, raw)

    @functools.lru_cache(None)
    def string(self, a, least=1):
        """A printable text at this address, or None"""
        if self.code(a) or (p := self.place(a)) is None: return None
        s = self.data[p:self.data.find(b"\0", p, p + 400)]
        return s.decode() if least <= len(s) < 399 and all(32 <= c < 127 or c in (9, 10, 13) for c in s) else None

    @functools.cached_property
    def lua(self):
        """Tables {name, function} that end with two zeros, as luaL_register takes them: [(address, [(name, function)])]"""
        out = []
        for part in (".rdata", ".data"):
            at, w = self.words(part); i = 0
            while i < len(w) - 1:
                j, rows = i, []
                while j < len(w) - 1 and self.code(w[j + 1]) and (s := self.string(w[j])) and NAME.match(s.encode()): rows.append((s, w[j + 1])); j += 2
                if rows and w[j] == 0 == w[j + 1]: out.append((at + 4 * i, rows)); i = j
                i += 1
        return out

    def lua_owner(self, table, near=0x600):
        """What Lua calls this table: the text pushed before it in 0x602C60 (state, name, table). A table without a name of its own gets the nearest one before it in the code, with a question mark"""
        want = b"\x68" + struct.pack("<I", table); p = self.text.find(want)
        if p < 0: return ""
        if self.text[p - 5] == 0x68 and (s := self.string(struct.unpack_from("<I", self.text, p - 4)[0], 2)): return s
        for q in range(p - 5, max(0, p - near), -1):
            if self.text[q] == 0x68 and (s := self.string(struct.unpack_from("<I", self.text, q + 1)[0], 4)) and NAME.match(s.encode()): return s + "?"
        return ""

    @functools.cached_property
    def classes(self):
        """Classes that kept their names (only libraries: network, sound, MFC): {address of the table of virtual functions: (name, place in the object, [bases])}"""
        types = {}
        for part in (".rdata", ".data"):
            at, raw, size, _ = self.parts[part]
            for m in re.finditer(rb"\.\?A[UVT][^\0]{1,390}\0", self.data[raw:raw + size]): types[at + m.start() - 8] = plain(m.group()[1:-1].decode("latin1"))
        at, w = self.words(".rdata"); found, out = {}, {}
        for i, x in enumerate(w):
            if x in types and i >= 3 and w[i - 3] == 0 and w[i - 2] < 0x10000 and self.fixed(w[i + 1]):
                tree = w[i + 1]; n, bases = self.word(tree + 8), self.word(tree + 12)
                found[at + 4 * (i - 3)] = types[x], w[i - 2], [types.get(self.word(self.word(bases + 4 * k)), "?") for k in range(1, min(n, 40))] if n and bases and self.fixed(bases) else []
        for i, x in enumerate(w[:-1]):
            if x in found and self.code(w[i + 1]): out[at + 4 * i + 4] = found[x]
        return out

    @functools.cached_property
    def tables(self):
        """Tables of virtual functions: runs of addresses of code to which code writes a pointer (mov [object], table). {address: [functions]}"""
        used = {struct.unpack_from("<I", m.group(1))[0] for m in re.finditer(rb"(?=(?:\xc7[\x00-\x07]|\xc7[\x40-\x47].|\xc7[\x80-\x87]....|\xc7\x04.|\xc7\x44..|\xc7\x84.....|[\xb8-\xbf\x68])(....))", self.text, re.S)}
        out = {}; at, w = self.words(".rdata"); heads = sorted({a for a in used if self.fixed(a) and a % 4 == 0 and self.code(self.word(a) or 0)} | set(self.classes)); known = set(heads)
        for a in heads:
            i = (a - at) // 4; rows = []
            while i < len(w) and self.code(w[i]) and (not rows or at + 4 * i not in known): rows.append(w[i]); i += 1
            if self.string(a, 4) is None: out[a] = rows
        return out

    # --- functions that nobody has marked

    @functools.cached_property
    def reader(self): r = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32); r.skipdata = True; return r

    def follow(self, a, taken, starts):
        """Walks through a function from its first instruction. Returns its pieces [(from, to)] and what it calls, or None when this is not code"""
        todo, seen, calls, count = [a], {}, set(), 0
        while todo:
            p = todo.pop()
            while p not in seen:
                if not self.code(p): return None
                if p != a and p in starts: break  # the next function, or a jump into it
                got = next(self.reader.disasm_lite(self.text[p - self.start:p - self.start + 16], p), None)
                if not got: return None
                _, size, name, arg = got; first = name.split()[0]; count += 1
                if first in STRANGE or count > 20000 or name == "int" or name == "add" and arg == "byte ptr [eax], al": return None
                seen[p] = p + size; p += size
                if first in ("ret", "int3", "ud2"): break
                if first == "call":
                    if arg.startswith("0x"):
                        if not self.code(int(arg, 0)): return None
                        calls.add(int(arg, 0))
                    continue
                if first[0] == "j" or first.startswith("loop"):
                    if arg.startswith("0x"):
                        to = int(arg, 0)
                        if not self.code(to): return None
                        alone = to in starts or taken[to - self.start] or first == "jmp" and to % 16 == 0 and self.text[to - self.start - 1] == 0xCC and abs(to - a) > 16
                        if alone: calls.add(to)
                        else: todo.append(to)
                    elif m := re.search(r"\*4 \+ (0x[0-9a-f]+)\]", arg): todo += self.jumps(int(m[1], 0))
                    if first == "jmp": break
        out = []
        for p in sorted(seen):
            if out and p <= out[-1][1]: out[-1][1] = max(out[-1][1], seen[p])
            else: out.append([p, seen[p]])
        return out, calls

    def jumps(self, table):
        """Targets of a switch: addresses of code, one after another, near the table"""
        out = []
        while (a := self.word(table)) and self.code(a) and abs(a - table) < 0x8000: out.append(a); table += 4
        return out

    def missing(self, known):
        """known: {first address: [(from, to)]}, the functions that Ghidra has. Returns the first addresses of the others"""
        taken = bytearray(len(self.text)); starts = set(known); found = set(); base = self.start
        def take(pieces):
            for a, b in pieces: taken[a - base:b - base] = b"\1" * (b - a)
        for pieces in known.values(): take(pieces)
        pointed = {x for part in (".rdata", ".data") for x in self.words(part)[1] if self.code(x)} | {f for _, rows in self.lua for _, f in rows}
        def new(a):
            if a in starts or taken[a - base]: return False
            got = self.follow(a, taken, starts)
            if not got: return False
            starts.add(a); found.add(a); take(got[0]); called.update(c for c in got[1] if c not in starts and not taken[c - base]); return True
        called = set(f for _, rows in self.lua for _, f in rows) | {f for rows in self.tables.values() for f in rows}
        while called: new(called.pop())
        p = 0; end = len(taken)
        while (p := taken.find(0, p)) >= 0:
            if fill := next((f for f in FILL if self.text.startswith(f, p)), None): p += len(fill); continue
            q = p + -p % 4; word = struct.unpack_from("<I", self.text, q)[0] if q + 4 <= end else 0
            if self.code(word) and abs(word - base - p) < 0x8000:  # the table of a switch, then often one of bytes
                while q + 4 <= end and self.code(word := struct.unpack_from("<I", self.text, q)[0]) and abs(word - base - p) < 0x8000: q += 4
            elif (p % 16 == 0 or base + p in pointed) and new(base + p):
                while called: new(called.pop())
                continue
            p = self.border(q, taken)
        return sorted(found)

    def border(self, p, taken):
        """The next place where a function may begin: a multiple of 16 after filling, or the end of what is free"""
        q = (p | 15) + 1; stop = taken.find(1, p); stop = len(taken) if stop < 0 else stop
        while q < stop and self.text[q - 1] not in (0xCC, 0x90): q += 16
        return min(q, stop) if stop > p else p + 1


@functools.cache
def _undecorate():
    f = ctypes.WinDLL("dbghelp").UnDecorateSymbolName; out = ctypes.create_string_buffer(2000)
    return lambda n, how: out.value.decode("latin1") if f(n.encode("latin1"), out, 2000, how) else n


def plain(name):
    """A C++ name as it was written: ?AVFoo@Bar@@ -> Bar::Foo"""
    if name[:1] != "?": return name
    return re.sub(r"\b(class|struct|union|enum) ", "", _undecorate()(name, 0x2800 if name.startswith("?A") else 0x1000))


def pieces(text): return [(int(a, 16), int(b, 16) + 1) for a, b in (r.split("-") for r in text.split(",") if r)]

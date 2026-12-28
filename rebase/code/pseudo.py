"""Pseudo-C from Ghidra, one function at a time: what it does to which object, and a shorter, readable form of it. Used by gamecode.py.

An object is described by a path from what the function knows:
    this, a1 (first argument), game (the main object), =7a8090 (what this function returns), @1d726e0 (what this global pointer leads to), &16db670 (a global object);
    then +124* what the pointer at 0x124 leads to, +8c& the part that begins at 0x8c
A field is written as its owner, a letter and the offset: this.f58. f float, d double, i 4 bytes, w 2, b 1, q 8, p pointer; v3 is the virtual function number 3.
"""
import re
from collections import Counter

GAME = 0xFE7228  # the pointer to the game's main object: all managers hang on it
SIZE = {"float": 4, "int": 4, "uint": 4, "undefined4": 4, "long": 4, "ulong": 4, "double": 8, "undefined8": 8, "longlong": 8, "ulonglong": 8, "short": 2, "ushort": 2, "undefined2": 2, "wchar_t": 2, "float10": 10, "code": 4}
LETTER = {"float": "f", "double": "d", "float10": "t", "short": "w", "ushort": "w", "undefined2": "w", "wchar_t": "w", "undefined8": "q", "longlong": "q", "ulonglong": "q", "char": "b", "byte": "b", "bool": "b", "undefined1": "b", "undefined": "b", "sbyte": "b"}
TYPE = r"(?:void|bool|char|sbyte|byte|short|ushort|int|uint|long|ulong|longlong|ulonglong|float|double|float10|wchar_t|size_t|code|undefined\d?)"
V, N = r"(?:§\d+§|[A-Za-z_]\w*)", r"(0x[0-9a-f]+|\d+)"
FAR = re.compile(rf"\*\((\w+) (\*+)\)\((\(u?int\))?({V}) \+ {N}\)")   # *(float *)((int)this + 0x58)
NEAR = re.compile(rf"\*\((\w+) (\*+)\)({V})(?![\w\[(])")               # *(float *)this
ITEM = re.compile(rf"(?<![\w§])({V})\[{N}\]")                          # param_1[0x16]
STAR = re.compile(rf"(?<=[()\s,!~\-*])\*({V})(?![\w\[(])")              # *param_1
PART = re.compile(rf"(?<!\*)\((?:{TYPE}|\w+) \*+\)\((\(u?int\))?({V}) \+ {N}\)")  # (void *)((int)this + 0x8c)
NEXT = re.compile(rf"(?<=[(,])({V}) \+ {N}(?=[,)])")                   # param_1 + 8 as an argument
CALL = re.compile(r"\bFUN_([0-9a-f]{8})\(")
CAST = re.compile(rf"\({TYPE}(?: \*+)?(?: ?\(\*\) \[\d+\])?\)")
MAKE = re.compile(r"\n *if \((DAT_\w+) == [^\n]{0,24}\) \{\n *\1 = FUN_\w+\(\);\n *\}")  # if (game == 0) game = make();
COPY = re.compile(r"( *)for \((\w+) = (\w+); \2 != 0; \2 = \2 \+ -1\) \{\n *\*(\w+) = \*(\w+);\n *\5 = \5 \+ 1;\n *\4 = \4 \+ 1;\n *\}")
FILL = re.compile(r"( *)for \((\w+) = (\w+); \2 != 0; \2 = \2 \+ -1\) \{\n *\*(\w+) = ([^;*]+);\n *\4 = \4 \+ 1;\n *\}")

SMALL = {}  # functions that only give back something small, {address: what, with @ for their argument}: a call of one is read and shown as that expression
TINY = re.compile(r"\s*(?:[\w:]+(?: \*+)?) ?(?:__\w+ )?FUN_\w{8}\((?:void|(\w+)( \*+)? ?(\w+))\)\s*\{\n  return ([^;\n]+);\n\}\s*$")
ASKED = re.compile(rf"\bFUN_([0-9a-f]{{8}})\(((?:\([\w ]+?\**\))*({V}))?\)")


def small(text):
    """The expression for SMALL, or None when the function does more than that"""
    m = TINY.match(text)
    if not m: return None
    kind, stars, name, e = m[1] or "", (m[2] or "").strip(), m[3], re.sub(r"^\(float10\)", "", m[4]); size = 1 if not stars or kind == "void" else 4 if len(stars) > 1 else SIZE.get(kind, 1); type = kind + " " + "*" * max(len(stars) - 1, 0)
    if name:
        if stars: e = re.sub(rf"\(int\){name}\b", "@", e); e = re.sub(rf"(?<![\w@]){name}\[{N}\]", lambda n: f"*({type.strip()} *)(@ + {int(n[1], 0) * size:#x})", e); e = re.sub(rf"(?<=[(*])\*{name}\b|^\*{name}\b", f"*({type.strip()} *)@", e); e = re.sub(rf"\b{name} \+ {N}", lambda n: f"@ + {int(n[1], 0) * size:#x}", e)
        e = re.sub(rf"\b{name}\b", "@", e)
        if "@" not in e or e.count("@") > 2 or len(e) > 70: return None
        e = re.sub(r"\(@ \+", "((int)@ +", e); e = re.sub(r"^@ \+ (\w+)$", r"(void *)((int)@ + \1)", e)
    elif not re.fullmatch(r"&?DAT_\w+", e): return None
    return e if re.match(r"\*?\(\w+ \*+\)[(@]|&?DAT_|@$", e) and " " not in re.sub(r"\([\w ]+\*+\)|@ \+ \w+", "", e) else f"({e})"


def plain(e):
    """Without casts and outer brackets"""
    e = e.strip()
    while True:
        if m := CAST.match(e): e = e[m.end():].strip()
        elif e[:1] == "(" and close(e, 0) == len(e) - 1: e = e[1:-1].strip()
        else: return e


def close(s, i):
    """The bracket that closes the one at i"""
    deep = 0
    for k in range(i, len(s)):
        if s[k] in "([": deep += 1
        elif s[k] in ")]":
            deep -= 1
            if not deep: return k
    return len(s)


def arguments(s, i):
    """What stands in the brackets that open at i, divided by commas"""
    end = close(s, i); out = []; deep = 0; last = i + 1
    for k in range(i + 1, end):
        if s[k] in "([": deep += 1
        elif s[k] in ")]": deep -= 1
        elif s[k] == "," and not deep: out.append(s[last:k]); last = k + 1
    return out + [s[last:end]] if s[i + 1:end].strip() else out


class Token:
    """A piece of a line that has been read: how to show it, the path to what it points to, the type of its value, and for a virtual function (its owner, number)"""
    __slots__ = "text", "path", "type", "field", "virtual", "zero"
    def __init__(self, text, path=None, type="int", field=None, virtual=None, zero=None): self.text, self.path, self.type, self.field, self.virtual, self.zero = text, path, type, field, virtual, zero


class Page:
    """One function. names: an object with function(address), data(address), field(path, offset, letter) for the readable form, or None when only the facts are needed"""

    def __init__(self, text, names=None):
        text = text.replace("thunk_FUN_", "FUN_"); self.names = names; head, _, body = text.partition("\n{\n"); head = " ".join(l for l in head.split("\n") if not l.startswith("/*")); self.warnings = re.findall(r"/\* WARNING: (.*?) \*/", text)
        m = re.match(r"(.*?)\s*(?:(__(?:thiscall|fastcall|cdecl|stdcall)) )?([^\s(]+)\((.*)\)\s*$", head.strip()) or re.match(r"()()()()", "")
        self.returns, self.convention = m[1], m[2]; params = [p.strip() for p in (m[4] or "").split(",") if p.strip() not in ("", "void")]; self.types = {}; self.params = []
        for p in params:
            t = re.match(r"(.*?)(\w+)(\s*\[\d+\])?$", p)
            if t: self.types[t[2]] = t[1].strip(); self.params.append(t[2])
        first, gap, rest = body.partition("\n  \n")
        if gap or re.match(r"(?:  \S.*;\n?)+$", first) and "=" not in first:
            for d in re.finditer(r"^  ([\w:<>, ]+?(?: \*+| \(\*)?) ?(\w+)\)?((?: ?\[\d+\])*);$", first, re.M): self.types[d[2]] = d[1].strip() + (" *" if d[3] else "")
            body = rest
        self.body = "\n" + body.rstrip().removesuffix("}").rstrip(); self.self = "this" if "this" in self.types else self.params[0] if self.convention == "__fastcall" and self.params else None
        self.env = {p: f"a{n}" for n, p in enumerate([p for p in self.params if p != self.self], 1)}; self.env[f"DAT_{GAME:08x}"] = "game"; self.types[f"DAT_{GAME:08x}"] = "undefined4 *"
        if self.self: self.env[self.self] = "this"
        self.short = {p: a for p, a in self.env.items() if a not in ("game",)}; self.calls, self.fields = [], Counter()  # [(function, [paths of arguments])], {(path, offset, letter, "r" or "w")}
        big = {m[1] for m in re.finditer(rf"\((?:int|uint)\)({V}) \+ ", self.body)} | {m[1] for m in ITEM.finditer(self.body) if int(m[2], 0) >= 4}
        self.objects = big & {n for n, t in self.types.items() if t.endswith("*")} | ({self.self} if self.self else set()) | {f"DAT_{GAME:08x}"}

    # --- expressions

    def show(self, v): return self.tokens[int(v[1:-1])].text if v[0] == "§" else self.short.get(v, v)
    def path(self, v): return self.tokens[int(v[1:-1])].path if v[0] == "§" else self.env.get(v, "").replace("?", "") or ("@" + v[4:].lstrip("0") if v.startswith("DAT_") else None)
    def type(self, v): return self.tokens[int(v[1:-1])].type if v[0] == "§" else self.types.get(v, "int")

    def token(self, *a, **k): self.tokens.append(Token(*a, **k)); return f"§{len(self.tokens) - 1}§"

    def read(self, v, offset, type, how):
        """The value at an offset of what v points to"""
        base = self.path(v); letter = "p" if type.endswith("*") else LETTER.get(type, "i"); t = self.tokens[int(v[1:-1])] if v[0] == "§" else None
        if t and t.zero and offset % 4 == 0:  # a table of virtual functions
            owner, path = t.zero; return self.token(f"{owner}.i0.{letter}{offset:x}", type=type, virtual=(owner, path, offset // 4))
        if base and base.count("*") + base.count("&") < 3:
            self.fields[base, offset, letter, how] += 1; path = f"{base}+{offset:x}*"
        else: path = None
        named = self.names and self.names.field(base, offset, letter)
        return self.token(named if named and named[0] != "." else f"{self.show(v)}{named or f'.{letter}{offset:x}'}", path, type, (base, offset), zero=(self.show(v), base) if offset == 0 else None)

    def line(self, s):
        """Every reading and writing through a pointer becomes a token; from the inside out"""
        self.tokens = []; indent = len(s) - len(s.lstrip()); whole = s
        def how(m, s): return "w" if not s[:m.start()].strip() and re.match(r"\s*=(?!=)", s[m.end():]) else "r"
        def far(m): size = 1 if m[3] or not self.type(m[4]).endswith("*") else self.size(m[4]); return self.read(m[4], int(m[5], 0) * size, m[1] + " *" * (len(m[2]) > 1), how(m, m.string))
        def near(m): return m[0] if m[1] == "code" and len(m[2]) == 1 else self.read(m[3], 0, m[1] + " *" * (len(m[2]) > 1), how(m, m.string))
        def item(m): return self.read(m[1], int(m[2], 0) * self.size(m[1]), self.type(m[1])[:-1].strip(), how(m, m.string)) if self.type(m[1]).endswith("*") and (m[1] in self.objects or m[1][0] == "§") else m[0]
        def star(m): return m[0] if self.type(m[1]).startswith("code") else self.read(m[1], 0, self.type(m[1])[:-1].strip(), how(m, m.string)) if self.type(m[1]).endswith("*") and (m[1] in self.objects or m[1][0] == "§") else m[0]
        def part(m):
            size = 1 if m[1] or not self.type(m[2]).endswith("*") else self.size(m[2]); offset = int(m[3], 0) * size; base = self.path(m[2]); return self.token(f"({self.show(m[2])}+{offset:#x})", f"{base}+{offset:x}&" if base and base.count("*") + base.count("&") < 3 else None, "void *")
        def asked(m): e = SMALL.get(int(m[1], 16)); return m[0] if e is None or ("@" in e) != bool(m[3]) else e.replace("@", m[3] or "")
        def next(m): return part(re.match(r"()(.+) \+ (.+)", m[0])) if self.type(m[1]).endswith("*") and (m[1] in self.objects or m[1][0] == "§") else m[0]
        while True:
            for pattern, f in ((ASKED, asked), (FAR, far), (ITEM, item), (NEAR, near), (STAR, star), (PART, part), (NEXT, next)):
                was = s; s = pattern.sub(f, s)
                if s != was: break
            else: return whole[:indent] + s.lstrip()

    def size(self, v): t = self.type(v)[:-1].strip(); return 4 if t.endswith("*") else SIZE.get(t, 1)

    def where(self, e):
        """The path of an expression, or None"""
        e = plain(e)
        if re.fullmatch(V, e): return self.path(e)
        if m := re.fullmatch(r"&DAT_0*([0-9a-f]+)", e): return "&" + m[1]
        if m := re.fullmatch(rf"({V}) \+ {N}", e): base = self.path(m[1]); return f"{base}+{int(m[2], 0) * (self.size(m[1]) if self.type(m[1]).endswith('*') else 1):x}&" if base and base.count("*") + base.count("&") < 3 else None
        if (m := CALL.match(e)) and close(e, m.end() - 1) == len(e) - 1: return "game" if m[1] == "0040a690" else "=" + m[1].lstrip("0")
        return None

    def lines(self):
        """The body line by line, with tokens. On the way notes what is passed to whom and what the variables hold ("?": this or that, depending on the way taken)"""
        body = MAKE.sub("", self.body); blocks = []
        for s in body.split("\n")[1:]:
            indent = len(s) - len(s.lstrip()); s = self.line(s)
            while blocks and blocks[-1][0] > indent:
                _, name, old = blocks.pop()
                if old and old != self.env.get(name): self.env[name] = "?"
            for m in CALL.finditer(s): self.calls.append((int(m[1], 16), [self.where(x) for x in arguments(s, m.end() - 1)[:6]]))
            for m in re.finditer(r"\(\*(?:\(code \*\))?§(\d+)§\)\(", s):
                if v := self.tokens[int(m[1])].virtual: self.calls.append(((v[1], v[2]), []))
            yield s
            for m in re.finditer(r"&(\w+)\b", s):  # the function called here may change it
                if m[1] in self.env: self.env[m[1]] = "?"
            if m := re.match(r"\s*(\w+) = (.*);$", s):
                p = self.where(m[2]); blocks.append((indent, m[1], self.env.get(m[1]))); self.env[m[1]] = p or ""
                if p and m[1] in self.types and not self.types[m[1]].endswith("*") and "*" in self.types.get(plain(m[2]), ""): self.types[m[1]] = "int"

    def facts(self):
        for _ in self.lines(): pass
        return self

    # --- the readable form

    def tidy(self):
        """Lines without declarations and casts, with names"""
        n = self.names; self.body = FILL.sub(r"\1fill(\4, \5, 4*\3);", COPY.sub(r"\1copy(\4, \5, 4*\3);", self.body)); out = []
        for s in self.lines():
            s = re.sub(r"\(\*(?:\(code \*\))?§(\d+)§\)\(", lambda m: self.virtual(self.tokens[int(m[1])]) + "(", s)
            s = re.sub(r"\((?:float|float10|double)\)§(\d+)§", lambda m: f"§{m[1]}§" if self.tokens[int(m[1])].type in ("float", "double", "float10") else m[0], s)
            s = re.sub(rf"\((?:{TYPE}|[A-Z]\w*)(?: \*+| ?\(\*\) \[\d+\])\)(?=[\w§&(*])", "", s); s = re.sub(r"\((?:float10|undefined4|int|uint)\)(?=this|§\d+§\)|&|p\w*Var|param_|\d)", "", s)
            while "§" in s: s = re.sub(r"§(\d+)§", lambda m: self.tokens[int(m[1])].text, s)
            s = re.sub(r"\bparam_\d+\b", lambda m: self.short.get(m[0], m[0]), s)
            s = re.sub(r"\bFUN_([0-9a-f]{8})\b", lambda m: n.function(int(m[1], 16)), s); s = re.sub(r"&?\b_?(?:DAT|PTR_\w*?|s_\w*?|u_\w*?|UNK|BYTE|FLOAT|INT|DWORD|float|int)_([0-9a-f]{8})\b", lambda m: n.data(int(m[1], 16), m[0][0] == "&"), s)
            s = re.sub(r"\bLAB_0*", "L_", s); s = re.sub(r"0x[0-9a-f]{6,8}\b", lambda m: n.number(m[0]), s); s = s[2:] if s.startswith("  ") else s
            s = re.sub(r"\b\d(?:\.\d+)?e-4[0-5]\b", lambda m: str(round(float(m[0]) / 1.401298e-45)), s)  # a small whole number shown as a float
            s = re.sub(r"'\\(?:x([0-9a-f]+)|0)'", lambda m: str(int(m[1] or "0", 16)), s); s = re.sub(r"\bthis_(\d+)\b", lambda m: f"object{int(m[1])}", s)
            if s.strip().startswith("else") and out and out[-1].strip() == "}": out[-1] += " " + s.strip()
            elif s.strip(): out.append(s.replace("(void)", "()"))
        while out and out[-1] == "return;": out.pop()
        return out

    def virtual(self, t):
        if not t.virtual: return f"(*{t.text})"
        owner, path, i = t.virtual; return self.names.virtual(owner, path, i)

    def head(self):
        """The arguments and what comes back"""
        args = [f"{self.short[p]}: {self.types[p]}".replace(" *", "*") if p != "this" else "this" for p in self.params]
        return f"({', '.join(args)})" + (f" -> {self.returns.replace(' *', '*')}" if self.returns not in ("void", "") else "")

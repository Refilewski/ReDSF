"""What other people wrote down about the game, in a small database beside ours: paragraphs of their documents and lines of their sources, by address and by word, and each of their texts whole.
find and show of gamecode.py use it when it is there. The folders it was read from are not needed any more.

    python others.py add driversf-forza MIT <folder>    reads this folder (again) under this name. Nothing in it is run
    python others.py add felony-rework "no licence" <folder> --words    a mod or a tool without addresses of Driver.exe: its programs are read whole, for find
    python others.py 0x8C2420                           everything about an address or a function, whole paragraphs
    python others.py wall contact                       the same for words that are in one paragraph
    python others.py read driversf-forza traffic.md 246-262    a whole text or some of its lines, as the answers above name them; without a file: which there are
    python others.py                                    what is in it

It stays in %USERPROFILE%/ghidra/index (DSF_INDEX) and is never published. These are findings of others: check them before they go into names.txt, and name the source.
"""
import os, re, sqlite3, sys, zlib
from pathlib import Path

FILE = Path(os.environ.get("DSF_INDEX") or Path.home() / "ghidra/index") / "others.db"; BASE, END = 0x401000, 0x2277000
ADDRESS = re.compile(r"(?<![0-9A-Za-z])(?:(?:thunk_)?(?:FUN|DAT|LAB|PTR|LUT|sub|loc|dword|off|flt)_(?:0x)?|0x)?(?:00(?=[4-9A-Fa-f][0-9A-Fa-f]{5}(?![0-9A-Za-z]))|0(?=[12][0-9A-Fa-f]{6}(?![0-9A-Za-z])))?([4-9A-Fa-f][0-9A-Fa-f]{5}|[12][0-9A-Fa-f]{6})(?![0-9A-Za-z])")
MODULE = re.compile(r"\bexe\"?\s*\+\s*(?:0x)?([0-9A-Fa-f]{5,7})(?![0-9A-Za-z])", re.I)
LISTS, WRITTEN, SOURCES, SKIP = {".jsonl"}, {".md", ".txt", ".tsv"}, {".cpp", ".c", ".h", ".hpp", ".inl", ".py", ".lua", ".cs", ".ini"}, {".git", "node_modules", "third_party", "src_dependency", "dependency", "safetyhook", "lua-5.1.2", "obj", "bin", "crossmatch"}  # crossmatch: DriverSFDecomp's list of the X360 version, which we do not use
TESTS = {"tests", "Tests"}  # kept whole and not searched: they repeat what the documents say
ABROAD = re.compile(r"/(fh\d|forza|roster|plates|paint|batch|web-builder|car-packages)", re.I)  # of driversf-forza: about Forza and about making files for it


def addresses(s):
    """Addresses of Driver.exe in a text. A bare number counts only when it is written as one: 0x8C2420, 008C2420, FUN_008c2420, Driver.exe+4C2420"""
    out = [int(m[1], 16) for m in ADDRESS.finditer(s) if not m[0][0].isdigit() or m[0][:2] in ("0x", "00") or m[0][0] == "0"] + [0x400000 + int(m[1], 16) for m in MODULE.finditer(s)]
    return [a for a in dict.fromkeys(out) if BASE <= a < END and a & 0xFFFF]


def paragraphs(s):
    """[(line, headings above it, text)] of a document: a paragraph, one point of a list or one row of a table"""
    out, heads, now, at, code = [], [], [], 0, False
    def close():
        if now: out.append((at, " > ".join(heads[-2:]), " ".join(l.strip() for l in now)[:2400])); now.clear()
    for n, l in enumerate(s.splitlines(), 1):
        t = l.strip()
        if t.startswith("```"): code = not code; close(); continue
        if (m := re.match(r"(#{1,6})\s+(.*)", l)) and not code: close(); del heads[len(m[1]) - 1:]; heads += [""] * (len(m[1]) - 1 - len(heads)) + [m[2].strip("# ")]; continue
        if not t: close(); continue
        if re.match(r"[-*+] |\d+[.)] |\|", t) and not code: close()
        if not now: at = n
        now.append(l)
    close(); return [(n, h, t) for n, h, t in out if not re.fullmatch(r"[|\s:-]+", t)]


def records(s):
    """The same of a list with one thing in each line (.jsonl) and its address in `va`: name, what it is, notes"""
    import json; out = []
    for n, l in enumerate(s.splitlines(), 1):
        try: d = json.loads(l)
        except ValueError: continue
        if not isinstance(d, dict) or not isinstance(d.get("va"), str) or not d.get("name"): continue
        name = f"{d['struct_name']} +{d.get('offset', '?')} {d['name']}: {d.get('type', '')}" if d.get("struct_name") else d["name"]; out.append((n, str(d.get("subsystem") or d.get("kind") or ""), " ".join(filter(None, (f"{d['va']} {name}.", *(str(d[k]) for k in ("signature", "notes") if d.get(k)), f"[{d['status']}]" if d.get("status") else "")))[:900]))
    return out


def source_lines(s):
    """The same of a program: a line with an address and the remark above it"""
    lines = s.splitlines(); out = []
    for i, l in enumerate(lines):
        if not addresses(l): continue
        k = i
        while k and i - k < 6 and re.match(r"\s*(//|#(?!include|define|if|endif)|\*|/\*|--)", lines[k - 1]) and not addresses(lines[k - 1]): k -= 1
        out.append((i + 1, "", " ".join(x.strip().lstrip("/*#- ") if n < i else x.strip() for n, x in enumerate(lines[k:i + 1], k))[:1200]))
    return out


def blocks(s):
    """A program without addresses: its parts between empty lines, with the function they are in"""
    out, now, at, inside = [], [], 0, ""
    for n, l in enumerate(s.splitlines() + [""], 1):
        if l.strip():
            at = at if now else n; now.append(l.strip())
            if m := re.match(r"(?:local )?function ([\w.:]+)|([\w.]+) = function|\s*(?:public|private|internal|protected|static|class|def) .*?(\w+)\s*[({:]", l): inside = m[1] or m[2] or m[3]
        elif now: out += [(at, inside, " ".join(now)[:1500])] if len(" ".join(now)) > 24 else []; now = []
    return out


def add(name, licence, folder, words=False, file=FILE):
    top, rows, whole, seen = Path(folder), [], [], set()
    if not top.is_dir(): raise ValueError(f"there is no folder {folder}")
    for at, sub, files in os.walk(top):
        sub[:] = [d for d in sub if d not in SKIP]
        for f in sorted(files):
            p = Path(at, f); kind = p.suffix.lower()
            if kind in LISTS and not words: rows += [(p.relative_to(top).as_posix(), *r) for r in records(p.read_text("utf-8", "replace"))]; whole.append((name, p.relative_to(top).as_posix(), zlib.compress(p.read_bytes(), 9))); continue
            if p.stat().st_size >= 4_000_000 or b"\0" in (raw := p.read_bytes())[:9000] or raw in seen: continue  # not a text, or the same once more (two versions of a mod)
            seen.add(raw); whole.append((name, p.relative_to(top).as_posix(), zlib.compress(raw, 9)))
            if kind in WRITTEN | SOURCES and not TESTS & set(p.relative_to(top).parts): s = raw.decode("utf-8", "replace"); rows += [(p.relative_to(top).as_posix(), *r) for r in (paragraphs(s) if kind in WRITTEN else blocks(s) if words else source_lines(s))]
    if not whole: raise ValueError(f"nothing to read in {folder}")
    db = sqlite3.connect(file, timeout=10)  # written into and not replaced: the MCP server may have it open
    with db:
        for order in ("BEGIN", "CREATE TABLE IF NOT EXISTS source(name TEXT PRIMARY KEY, licence TEXT, many INT)", "CREATE TABLE IF NOT EXISTS said(id INTEGER PRIMARY KEY, name TEXT, file TEXT, line INT, head TEXT, s TEXT, many INT)", "CREATE TABLE IF NOT EXISTS about(a INT, id INT)", "CREATE INDEX IF NOT EXISTS bya ON about(a)", "CREATE INDEX IF NOT EXISTS byname ON said(name)", "CREATE TABLE IF NOT EXISTS whole(name TEXT, file TEXT, z BLOB, PRIMARY KEY(name, file))"): db.execute(order)
        db.execute("DELETE FROM about WHERE id IN (SELECT id FROM said WHERE name = ?)", (name,)); db.execute("DELETE FROM said WHERE name = ?", (name,)); db.execute("DELETE FROM whole WHERE name = ?", (name,)); db.executemany("INSERT INTO whole VALUES(?, ?, ?)", whole); found = set()
        for where, n, head, s in rows:
            on = [] if words else addresses(s); i = db.execute("INSERT INTO said(name, file, line, head, s, many) VALUES(?, ?, ?, ?, ?, ?)", (name, where, n, head, s, len(on))).lastrowid; db.executemany("INSERT INTO about VALUES(?, ?)", [(a, i) for a in on]); found.update(on)
        db.execute("INSERT OR REPLACE INTO source VALUES(?, ?, ?)", (name, licence, len(rows)))
    db.close(); return f"{name} ({licence}): {len(whole)} texts whole, {len(rows)} paragraphs, {len(found)} addresses of Driver.exe"


class Others:
    def __init__(self, file=FILE): self.db = sqlite3.connect(f"file:{Path(file).as_posix()}?mode=ro", uri=True, check_same_thread=False); self.ask = lambda s, *a: self.db.execute(s, a).fetchall()

    def about(self, a, end=None):
        """[(where, headings, text)] on an address or on one inside a function: first what names its beginning, then what names the fewest others"""
        return [(f"{n} {f}:{l}", h, s) for n, f, l, h, s in self.ask("SELECT name, file, line, head, s FROM said JOIN (SELECT id AS i, MAX(a = ?) AS first FROM about WHERE a >= ? AND a < ? GROUP BY id) ON i = id ORDER BY first DESC, many > 6, LENGTH(s) < 60, many, id", a, a, end or a + 1)]

    def known(self, functions):
        """Those of these functions whose beginning someone wrote about"""
        return [f for f in functions if self.ask("SELECT 1 FROM about WHERE a = ? LIMIT 1", f)]

    def words(self, fits, first):
        """The same for words: fits decides, first is one of them. First what names addresses of the program, last what is about other games"""
        rows = [(f"{n} {f}:{l}", h, s, m) for n, f, l, h, s, m in self.ask("SELECT name, file, line, head, s, many FROM said WHERE s LIKE ? OR head LIKE ?", *[f"%{first}%"] * 2) if fits(f"{h} {s}")]; return [r[:3] for r in sorted(rows, key=lambda r: (bool(ABROAD.search(r[0])), not r[3], Path(r[0].rpartition(":")[0]).suffix not in WRITTEN, not fits(r[1]), r[3] > 6))]

    def files(self, name, part=""):
        """Names of the texts of a source, with this in them. The very name wins over names that only hold it"""
        all = [f for f, in self.ask("SELECT file FROM whole WHERE name = ? ORDER BY file", name)]; return [f for f in all if f == part or f.rpartition("/")[2] == part] or [f for f in all if part.lower() in f.lower()]

    def read(self, name, file):
        z = self.ask("SELECT z FROM whole WHERE name = ? AND file = ?", name, file); return zlib.decompress(z[0][0]).decode("utf-8", "replace") if z else None

    def list(self): return [f"{n} ({l}): {m} paragraphs, {self.ask('SELECT COUNT(DISTINCT a) FROM about JOIN said USING(id) WHERE name = ?', n)[0][0]} addresses" for n, l, m in self.ask("SELECT * FROM source ORDER BY name")]


def short(row, a=None, size=330):
    """One line about a paragraph, with the part around the address"""
    where, head, s = row; at = 0
    if a and (m := next((m for m in ADDRESS.finditer(s) if int(m[1], 16) == a), None)): at = max(0, min(m.start() - size // 3, len(s) - size))
    return f"{where}" + (f" ({head[-70:]})" if head else "") + ": " + ("..." if at else "") + s[at:at + size] + ("..." if at + size < len(s) else "")


def main(a):
    if a[:1] == ["add"]: words = "--words" in a; a = [x for x in a if x != "--words"]; print(add(a[1], a[2], a[3], words)); return
    if not FILE.exists(): sys.exit("Nothing was added yet: python others.py add <name> <licence> <folder>")
    o = Others()
    if not a: print("\n".join(o.list())); return
    if a[0] == "read":
        some = o.files(a[1], a[2] if len(a) > 2 else "")
        if len(some) != 1 or len(a) < 3: print("\n".join(some[:400]) or "Nothing."); return
        lines = o.read(a[1], some[0]).splitlines(); m = re.fullmatch(r"(\d+)(?:-(\d+))?", a[3]) if len(a) > 3 else None; first = int(m[1]) if m else 1; print("\n".join(lines[first - 1:int(m[2] or m[1]) if m else None])); return
    import gamecode
    if len(a) == 1 and re.fullmatch("(0x)?[0-9A-Fa-f]{6,8}", a[0]): c = gamecode.code(); x = int(a[0], 16); f = c.at(x); rows = o.about(f, f + c.one("SELECT size FROM function WHERE a = ?", f)) if f else o.about(x)
    else: want = [gamecode.wordly(w) for w in a]; rows = o.words(lambda s: all(w.search(s) for w in want), a[0])
    print("\n\n".join(f"{w}  [{h}]\n{s}" for w, h, s in rows[:25]) + (f"\n\n... {len(rows) - 25} more" if len(rows) > 25 else "") if rows else "Nothing.")


if __name__ == "__main__":
    try: main(sys.argv[1:])
    except (ValueError, OSError, IndexError) as e: sys.exit(f"Error: {e}")

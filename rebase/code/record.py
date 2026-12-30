"""Recorder of functions: every call of a function of the running original with what it got and what it gave back, kept in a file. Hooks by Frida; the game's files are not touched, and the game gets its own code back at the end.

  python record.py play SCRIPT NAME ...   plays a script of both.py (compare/plays) in the original and records meanwhile. --runs N: so many times, --out FILE: another name, --fast N
  python record.py for SECONDS NAME ...   records whatever happens now
  python record.py show FILE [NUMBER]     what is in a recording; with a number one call, field by field
  python record.py apart FILE [FILE]      two recordings, or the runs of one: the first call where the same drive is no longer the same, and which fields
  python record.py list                   the functions that are described here

A NAME is one of KNOWN below, or a description of its own: car.step(this:0x1400*,a1:4,x:f). Arguments in their order on the stack, `this` is ecx.
  :f :i   the argument itself          :N   it points at N bytes, kept as they were before the call     :N*  before and after     :N!  only after
The file (out/calls/*.calls, never in git): one line of JSON, then for each call the words function, caller, thread, run, answer, milliseconds and the kept bytes in the order of `fields`. In Rust: engine/src/bin/check.rs, `check calls FILE`.
"""
import json, re, struct, sys, time
from pathlib import Path
import numpy as np
HERE = Path(__file__).resolve().parent
for p in (HERE, HERE.parent / "common", HERE.parent / "compare"):
    if str(p) not in sys.path: sys.path.insert(0, str(p))
import gamecode
OUT = HERE / "out/calls"; HEAD = 6

KNOWN = {n.split("(")[0]: n for n in (
    "contact.solve(out:0x10!,speed:0x10,friction:f,bounce:f,hold:f,inverse:0x30,mass:0x30)",
    "contact.change(contact:0x310,changed:0x310*,a3:i,a4:i)",
    "contact.corner(contact:0x310,changed:0x310*,a3:i)",
    "car.step(this:0x1400*,specification:4,controls:0x40)",
)}

SCRIPT = """
const list = %s; let kept = [], size = 0, run = 0, lost = 0; const start = Date.now();
function flush() { if (!kept.length) return; const all = new Uint8Array(size); let at = 0; for (const b of kept) { all.set(b, at); at += b.length; } kept = []; size = 0; send('calls', all.buffer); }
function bytes(p, n) { return new Uint8Array(p.readByteArray(n)); }
list.forEach((f, number) => {  // a function that begins with a jump (0xe9) is one where our own bridge sits, such as car.step: Frida goes in front of it
  const a = ptr(f.address), first = Array.from(bytes(a, f.bytes.length)); if (first[0] !== 0xe9 && first.some((x, i) => x !== f.bytes[i])) throw new Error(f.name + ': its first bytes are not those of Driver.exe, something else has changed it');
  const before = f.fields.filter(x => x.when === 'before'), after = f.fields.filter(x => x.when === 'after'), whole = 24 + f.fields.reduce((n, x) => n + x.size, 0);
  Interceptor.attach(a, {
    onEnter(args) {
      try {
        const out = new Uint8Array(whole); let at = 24; this.ecx = this.context.ecx; this.from = this.returnAddress; this.points = after.map(x => x.arg < 0 ? this.ecx : args[x.arg]); this.run = run;
        const sp = this.context.esp.add(4);
        for (const x of before) { out.set(bytes(x.kind === 'at' ? (x.arg < 0 ? this.ecx : args[x.arg]) : sp.add(4 * x.arg), x.size), at); at += x.size; }
        this.out = out; this.at = at; this.t = Date.now() - start;
      } catch (e) { this.out = null; lost++; }
    },
    onLeave(answer) {
      if (!this.out) return;
      try { after.forEach((x, i) => { this.out.set(bytes(this.points[i], x.size), this.at); this.at += x.size; }); } catch (e) { lost++; return; }
      new Uint32Array(this.out.buffer, 0, 6).set([number, this.from.toUInt32(), this.threadId, this.run, answer.toUInt32(), this.t]); kept.push(this.out); size += whole; if (size > 4e6) flush();
    }});
});
setInterval(flush, 100);
rpc.exports = { run(n) { run = n; }, end() { Interceptor.detachAll(); Interceptor.flush(); flush(); return lost; } };
"""


def described(text):
    """A function as the script above and the reader need it: name, address, fields {name, when, kind, arg, size}, those kept before the call first"""
    text = KNOWN.get(text, text); m = re.fullmatch(r"\s*([\w.]+)\s*\((.*)\)\s*", text)
    if not m: raise ValueError(f"{text!r}: not known, so describe it like car.step(this:0x1400*,a1:4). Known: {', '.join(KNOWN)}")
    a = gamecode.code().address(m[1])
    if a is None: raise ValueError(f"no function is called {m[1]!r}")
    fields, arg = [], 0
    for part in filter(None, (p.strip() for p in m[2].split(","))):
        w = re.fullmatch(r"(\w+):(?:([fi])|(0x[0-9a-fA-F]+|\d+)([*!]?))", part)
        if not w: raise ValueError(f"{part!r} is not understood, see the head of record.py")
        n = -1 if w[1] == "this" else arg; arg += n >= 0
        if w[2]: fields.append({"name": w[1], "when": "before", "kind": w[2], "arg": n, "size": 4}); continue
        size = int(w[3], 0)
        if size % 4 or not size: raise ValueError(f"{part}: whole words of 4 bytes only")
        fields += [{"name": w[1], "when": when, "kind": "at", "arg": n, "size": size} for when in {"": ["before"], "*": ["before", "after"], "!": ["after"]}[w[4]]]
    fields.sort(key=lambda f: f["when"] == "after"); return {"name": m[1], "address": a, "fields": fields}


class Tape:
    """with Tape(FILE, names) as t: ... ; t.run(1) marks the next run"""
    def __init__(self, file, names, pid=None): self.file, self.pid = Path(file), pid; self.functions = [described(n) for n in names]; self.lost = 0; self.wrong = []; self.saved = 0

    def __enter__(self):
        import frida, live
        g = live.Game(self.pid); own = gamecode.code().exe
        for f in self.functions: at = own.place(f["address"]); f["bytes"] = list(own.data[at:at + 8])
        self.file.parent.mkdir(parents=True, exist_ok=True); self.part = self.file.with_suffix(".part"); self.f = open(self.part, "wb")
        self.f.write(json.dumps({"functions": [{k: v for k, v in f.items() if k != "bytes"} for f in self.functions]}).encode() + b"\n")
        try: self.session = frida.attach(g.pid); self.script = self.session.create_script(SCRIPT % json.dumps(self.functions)); self.script.on("message", self.told); self.script.load()
        except Exception: self.leave(); raise
        if self.wrong: self.leave(); raise ValueError(self.wrong[0])
        return self

    def told(self, m, data):
        if m["type"] == "error": self.wrong.append(m.get("description", "?"))
        elif data: self.f.write(data); self.saved += len(data)

    def run(self, n): self.script.exports_sync.run(n)

    def leave(self):
        self.f.close()
        if hasattr(self, "session"): self.session.detach()

    def __exit__(self, kind, *_):
        try: self.lost = self.script.exports_sync.end(); time.sleep(.3)  # the last messages are still on their way
        finally: self.leave()
        if self.wrong and not kind: raise ValueError("the recorder stopped: " + self.wrong[0])
        if not kind: self.part.replace(self.file)


class Calls:
    """A recording: .all = [(function, {caller, thread, run, answer, ms}, {(field, when): words})]"""
    def __init__(self, file):
        with open(file, "rb") as f: self.functions = json.loads(f.readline())["functions"]; b = f.read()
        self.all = []; at = 0
        while at + 4 * HEAD <= len(b):
            n, *head = struct.unpack_from("<6I", b, at); at += 4 * HEAD
            if n >= len(self.functions): raise ValueError(f"{file}: broken at byte {at}")
            f = self.functions[n]; kept = {}
            if at + sum(x["size"] for x in f["fields"]) > len(b): raise ValueError(f"{file}: cut off")
            for x in f["fields"]: kept[x["name"], x["when"]] = np.frombuffer(b, "<u4", x["size"] // 4, at); at += x["size"]
            self.all.append((f, dict(zip(("caller", "thread", "run", "answer", "ms"), head)), kept))

    def of(self, name, run=None): return [c for c in self.all if c[0]["name"] == name and run in (None, c[1]["run"])]


def real(v): return float(np.uint32(v).view("<f4"))
def told(v):
    r = real(v); return f"{r:.7g}" if v and 1e-6 < abs(r) < 1e9 else str(int(np.uint32(v).view("<i4"))) if v < 1 << 20 or v > 0xFFF00000 else f"{int(v):#x}"


def names(function, field):
    """{offset: name} of what a pointer leads to, as far as the database has names"""
    c = gamecode.code(); kind = c.owner(function["address"]) if field == "this" else c.thing(field) if field != "controls" else c.thing("controls")
    return {o: n for o, (n, _) in c.members(kind).items()} if kind else {}


def summary(file):
    t = Calls(file); out = [f"{len(t.all)} calls"]
    for f in t.functions:
        got = t.of(f["name"]); by = {}
        for _, h, _ in got: by[h["caller"]] = by.get(h["caller"], 0) + 1
        out.append(f"{f['name']} {f['address']:#x}: {len(got)} calls in {len({h['run'] for _, h, _ in got})} runs and {len({h['thread'] for _, h, _ in got})} threads, from " + (", ".join(f"{gamecode.code().where(a)} ({n})" for a, n in sorted(by.items(), key=lambda x: -x[1])[:5]) or "nowhere"))
        for x in f["fields"]:
            if x["when"] == "after" and (key := (x["name"], "before")) in (got[0][2] if got else {}): out.append(f"   {x['name']}: changed in {sum((k[key] != k[x['name'], 'after']).any() for _, _, k in got)}")
    return "\n".join(out)


def one(file, number):
    f, h, kept = Calls(file).all[number]; out = [f"{f['name']} from {gamecode.code().where(h['caller'])}, run {h['run']}, {h['ms']} ms, answer {told(h['answer'])}"]
    for (name, when), w in kept.items():
        known = names(f, name) if len(w) > 1 else {}; was = kept.get((name, "before")) if when == "after" else None; out.append(f"  {name} {when}" + (": " + (told(w[0]) if len(w) == 1 else "") if was is None else ", only what changed:"))
        if len(w) > 1: out += gamecode.many([f"    +{4 * i:#05x} {known.get(4 * i, ''):20} {told(v)}" + (f"   (was {told(was[i])})" if was is not None else "") for i, v in enumerate(w) if (v if was is None else v != was[i])], 60)
    return "\n".join(out)


def moved(a, b, floor):
    """Words of two states that differ and are numbers, not addresses: [(word, a, b, how much)], the largest part of their own size first"""
    out = []
    for i in np.flatnonzero(a != b):
        x, y = real(a[i]), real(b[i])
        if not all(v == 0 or 1e-7 < abs(v) < 1e7 for v in (x, y)): continue  # an address, a counter, a mark
        if (d := abs(x - y)) > floor: out.append((int(i), x, y, d / max(abs(x), abs(y))))
    return sorted(out, key=lambda r: -r[3])


def apart(first, second=None, floor=1e-5, limit=12):
    """Where two recordings of the same drive part: by their inputs, call after call"""
    a = Calls(first); b = Calls(second) if second else a; runs = sorted({h["run"] for _, h, _ in a.all} - {0}); out = []  # run 0 is the getting ready
    if not second and len(runs) < 2: raise ValueError("one run only: record with --runs 2, or name a second file")
    for f in a.functions:
        one_, two = a.of(f["name"], None if second else runs[0]), b.of(f["name"], None if second else runs[1]); out.append(f"{f['name']}: {len(one_)} and {len(two)} calls")
        if not one_ or not two: continue
        for n, ((_, _, p), (_, _, q)) in enumerate(zip(one_, two)):
            rows = [(k, *r) for k in p if k[1] == "before" for r in moved(p[k], q[k], floor)]
            if rows: known = {k[0]: names(f, k[0]) for k, *_ in rows}; out.append(f"  call {n} is the first with a difference, {len(rows)} numbers:"); out += gamecode.many([f"    {k[0]}+{4 * i:#05x} {known[k[0]].get(4 * i, ''):20} {x:.7g} and {y:.7g}" for k, i, x, y, _ in rows], limit); break
        else: out.append("  the same in every call")
    return "\n".join(out)


def play(script, names_, runs=1, out=None, fast=5, say=print):
    """A script of both.py in the original, recorded from its first order on"""
    import both
    file = both.files([script])[0]; s = both.read(file); both.started(say); p = both.Both(); target = Path(out) if out else OUT / f"{file.stem}.calls"
    for f in map(described, names_): pass  # a mistake in a description is told before the game is asked for anything
    p.lua("return ''"); p.clock(1, 0); p.clock(0, 0)  # the bridge puts its own hooks in first
    try:
        with p.ground(s), Tape(target, names_) as t:
            texts = []
            for n in range(runs): texts.append(p.play(s, fast, before=lambda n=n: t.run(n + 1))); t.run(0)
    finally: p.close()
    for n, text in enumerate(texts, 1): target.with_name(f"{target.stem}-{n}.txt").write_text(text, "utf-8", newline="\n")
    say(f"{target}: {t.saved} bytes, {t.lost} calls lost"); return target


def main(a):
    def take(n, d, kind=int): return (kind(a.pop(a.index(n) + 1)), a.remove(n))[0] if n in a else d
    runs, out, fast = take("--runs", 1), take("--out", None, str), take("--fast", 5)
    def file(x): return next((p for p in (Path(x), OUT / x, OUT / f"{x}.calls") if p.is_file()), Path(x))
    what = a[0] if a else ""
    if what == "list": print("\n".join(KNOWN.values()))
    elif what == "play" and len(a) > 2: print(summary(play(a[1], a[2:], runs, out and OUT / f"{out}.calls", fast)))
    elif what == "for" and len(a) > 2:
        target = OUT / f"{out or 'now'}.calls"
        with Tape(target, a[2:]): time.sleep(float(a[1]))
        print(summary(target))
    elif what == "show" and len(a) > 1: print(one(file(a[1]), int(a[2])) if len(a) > 2 else summary(file(a[1])))
    elif what == "apart" and len(a) > 1: print(apart(*map(file, a[1:3])))
    else: raise SystemExit(__doc__)


if __name__ == "__main__":
    try: main(sys.argv[1:])
    except (ValueError, OSError) as e: raise SystemExit(str(e))

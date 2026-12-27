"""MCP server dsf-physics: recordings of the game's physics and the assembly of Driver.exe. It only reads."""
import functools, struct, sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "common"))
import asm, dsflog
from paths import EXE
from stdio_mcp import INTEGER, NUMBER, STRING, Server, list_of, text

server = Server("dsf-physics"); SESSION, ADDRESS = text("name of the session; the newest without it"), text("address, e.g. 0x8C0DF0")
def num(v): return v if isinstance(v, int) else int(str(v), 0)

@functools.cache
def exe():
    import pefile
    p = pefile.PE(str(EXE), fast_load=True); base = p.OPTIONAL_HEADER.ImageBase
    return EXE.read_bytes(), [(s.Name.rstrip(b"\0").decode("latin1"), base + s.VirtualAddress, min(s.Misc_VirtualSize, s.SizeOfRawData), s.PointerToRawData, s.Characteristics & 0x20000000) for s in p.sections]

@server.tool("List of the recordings, the newest first.")
def sessions(): return "\n".join(dsflog.sessions()) or "No recordings."

@server.tool("A session in short: the car, number of records, runs 0-100 and braking, F8 marks.", session=SESSION)
def summary(session=None): return dsflog.summary(session)

@server.tool("Names of the fields for the tool series.")
def fields():
    return "\n".join([f"{k}: {v}" for k, v in dsflog.DERIVED.items()] + [f"{k}: {b}+{o:#x}, {d}" for k, (b, o, d) in dsflog.FIELDS.items()]
                     + ["Raw: obj:0x98 (after the step), obj0:0x98 (before), ctl:0xD8, ctl0:0xD8; add :I, :i or :B for whole numbers"])

@server.tool("Values of fields of the player's car, step by step.", fields=list_of(STRING), start=NUMBER, end=NUMBER, every=INTEGER, limit=INTEGER, session=SESSION)
def series(fields, start=None, end=None, every=1, limit=400, session=None): return dsflog.series(session, fields, start, end, every, min(limit, 5000))

@server.tool("F8 marks, changes of the car and opened files.", contains=STRING, limit=INTEGER, session=SESSION)
def events(contains="", limit=200, session=None):
    e = [f"{t:.2f} s: {s}" for t, s in dsflog.load(session).events() if contains.lower() in s.lower()]
    return "\n".join(e[:limit] + ([f"... {len(e) - limit} more"] if len(e) > limit else [])) or "No events."

@server.tool("Parameters pN of the player's car, read from the memory of the game.", numbers=list_of(INTEGER), session=SESSION)
def params(numbers, session=None):
    for i in numbers:
        if not 0 <= i < 608: raise ValueError(f"p{i}: the number is outside 0-607")
    return "\n".join(f"from {t:.1f} s: " + ", ".join(f"p{i} = {p[i]:g}" for i in numbers) for t, p in dsflog.load(session).specs()) or "No parameters of the player's car in this recording."

@server.tool("Assembly of a part of Driver.exe, with the constants and texts it reads.", address=ADDRESS, length=text("bytes, 0x100 without it, at most 0x2000"))
def disasm(address, length=0x100): a = num(address); return "\n".join(asm.dis(a, a + min(num(length), 0x2000))) or "No code at this address."

@server.tool("Places in Driver.exe that call an address or contain it. Bytes are compared, so accidental hits are possible.", address=ADDRESS)
def refs(address):
    target = num(address); d, sections = exe(); out = []; want = struct.pack("<I", target)
    for name, va, n, ra, code in sections:
        end = ra + n; p = d.find(want, ra, end)
        while p >= 0: out.append((va + p - ra, name, "address")); p = d.find(want, p + 1, end)
        for op, label in ((b"\xE8", "call"), (b"\xE9", "jmp")) if code else ():
            p = d.find(op, ra, end - 4)
            while p >= 0:
                if (va + p - ra + 5 + int.from_bytes(d[p + 1:p + 5], "little")) & 0xFFFFFFFF == target: out.append((va + p - ra, name, label))
                p = d.find(op, p + 1, end - 4)
    return f"{len(out)} references to {target:#x}\n" + "\n".join(f"{a:#x} {s} {k}" for a, s, k in sorted(out)[:300])

if __name__ == "__main__": server.run()

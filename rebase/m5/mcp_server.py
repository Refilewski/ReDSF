"""Serwer MCP (stdio, bez bibliotek): logi fizyki z oryginału i asembler Driver.exe. Tylko odczyt."""
import json, os, struct, sys, traceback
sys.dont_write_bytecode = True
import asm
import dsflog

def exe():
    if not hasattr(exe, "d"):
        with open(asm.EXE, "rb") as f: exe.d = f.read()
        d = exe.d; o = struct.unpack_from("<I", d, 0x3C)[0]; n, opt = struct.unpack_from("<H", d, o + 6)[0], struct.unpack_from("<H", d, o + 20)[0]
        base = struct.unpack_from("<I", d, o + 0x34)[0]; exe.sec = []
        for i in range(n):
            s = o + 24 + opt + 40 * i; vs, va, rs, ra = struct.unpack_from("<4I", d, s + 8)
            exe.sec.append((d[s:s + 8].rstrip(b"\0").decode("latin1"), base + va, min(vs, rs), ra, struct.unpack_from("<I", d, s + 36)[0] & 0x20000000))
    return exe.d, exe.sec

def num(v): return v if isinstance(v, int) else int(str(v), 0)

def disasm(adres, dlugosc=0x100):
    a, n = num(adres), min(num(dlugosc), 0x2000)
    return "\n".join(asm.dis(a, a + n)) or "Brak kodu pod tym adresem."

def refs(adres):
    """call/jmp rel32 i bezwzględne wystąpienia adresu. Dopasowanie bajtów: przypadkowe trafienia możliwe."""
    target = num(adres); d, secs = exe(); out = []
    want = struct.pack("<I", target)
    for name, va, n, ra, code in secs:
        end = ra + n
        p = d.find(want, ra, end)
        while p >= 0: out.append((va + p - ra, name, "adres")); p = d.find(want, p + 1, end)
        if not code: continue
        for op, label in ((b"\xE8", "call"), (b"\xE9", "jmp")):
            p = d.find(op, ra, end - 4)
            while p >= 0:
                if (va + p - ra + 5 + int.from_bytes(d[p + 1:p + 5], "little")) & 0xFFFFFFFF == target: out.append((va + p - ra, name, label))
                p = d.find(op, p + 1, end - 4)
    out.sort()
    return f"{len(out)} odwołań do {target:#x}\n" + "\n".join(f"{a:#x} {s} {k}" for a, s, k in out[:300])

def names():
    return "\n".join([f"{k}: {v}" for k, v in dsflog.DERIVED.items()] + [f"{k}: {b}+{o:#x}, {d}" for k, (b, o, d) in dsflog.FIELDS.items()]
                     + ["Surowe: obj:0x98 (po kroku), obj0:0x98 (przed), ctl:0xD8, ctl0:0xD8; dopisek :I, :i, :B dla liczb całkowitych"])

def params(numery, sesja=None):
    rows = list(dsflog.load(sesja).specs())
    if not rows: return "Brak specyfikacji auta gracza w logu."
    for i in numery:
        if not 0 <= i < 608: raise ValueError(f"p{i}: numer poza zakresem 0-607")
    return "\n".join(f"od {t:.1f} s: " + ", ".join(f"p{i} = {p[i]:g}" for i in numery) for t, p in rows)

def events(sesja=None, zawiera="", limit=200):
    e = [f"{t:.2f} s: {s}" for t, s in dsflog.load(sesja).events() if zawiera.lower() in s.lower()]
    return "\n".join(e[:limit] + ([f"... {len(e) - limit} więcej"] if len(e) > limit else [])) or "Brak zdarzeń."

S, N, I = {"type": "string"}, {"type": "number"}, {"type": "integer"}
SES = {"type": "string", "description": "nazwa sesji; bez niej najnowsza"}
ADR = {"type": "string", "description": "adres, np. 0x8C0DF0"}
TOOLS = {
    "sesje": ("Lista nagranych logów, od najnowszego.", {}, [], lambda: "\n".join(dsflog.sessions()) or "Brak logów."),
    "podsumowanie": ("Opis sesji: auto, liczba rekordów, próby 0-100 i hamowania, znaczniki F8.", {"sesja": SES}, [], lambda sesja=None: dsflog.summary(sesja)),
    "pola": ("Nazwy pól do narzędzia przebieg.", {}, [], names),
    "przebieg": ("Wartości pól auta gracza krok po kroku.", {"pola": {"type": "array", "items": S}, "od": N, "do": N, "co_ile": I, "limit": I, "sesja": SES}, ["pola"],
                 lambda pola, sesja=None, od=None, do=None, co_ile=1, limit=400: dsflog.series(sesja, pola, od, do, co_ile, min(limit, 5000))),
    "zdarzenia": ("Znaczniki F8, zmiany auta i otwierane pliki.", {"zawiera": S, "limit": I, "sesja": SES}, [], events),
    "parametry": ("Parametry pN auta gracza odczytane z pamięci gry.", {"numery": {"type": "array", "items": I}, "sesja": SES}, ["numery"], params),
    "asembler": ("Asembler fragmentu Driver.exe (dumpbin).", {"adres": ADR, "dlugosc": {"type": "string", "description": "bajty, domyślnie 0x100, najwyżej 0x2000"}}, ["adres"], disasm),
    "odwolania": ("Miejsca w Driver.exe, które wołają adres albo go zawierają.", {"adres": ADR}, ["adres"], refs),
}

def handle(m):
    k, p = m.get("method"), m.get("params") or {}
    if k == "initialize":
        return {"protocolVersion": p.get("protocolVersion", "2025-06-18"), "capabilities": {"tools": {}}, "serverInfo": {"name": "dsf-fizyka", "version": "1"}}
    if k == "ping": return {}
    if k == "tools/list":
        return {"tools": [{"name": n, "description": d, "inputSchema": {"type": "object", "properties": a, "required": r}, "annotations": {"readOnlyHint": True}} for n, (d, a, r, _) in TOOLS.items()]}
    if k == "tools/call":
        try: text, bad = TOOLS[p["name"]][3](**(p.get("arguments") or {})), False
        except (ValueError, KeyError, TypeError, OSError) as e: text, bad = f"Błąd: {e}", True
        except Exception: text, bad = traceback.format_exc(), True
        return {"content": [{"type": "text", "text": text}], "isError": bad}
    raise LookupError(k)

if __name__ == "__main__":
    out = sys.stdout.buffer; sys.stdout = sys.stderr       # stdout tylko dla protokołu
    for line in sys.stdin.buffer:
        if not line.strip(): continue
        m = None
        try:
            m = json.loads(line)
            if "id" not in m: continue
            r = {"jsonrpc": "2.0", "id": m["id"], "result": handle(m)}
        except LookupError as e: r = {"jsonrpc": "2.0", "id": m["id"], "error": {"code": -32601, "message": f"Nieznana metoda {e}"}}
        except ValueError: r = {"jsonrpc": "2.0", "id": None, "error": {"code": -32700, "message": "Zły JSON"}}
        out.write(json.dumps(r, ensure_ascii=False).encode() + b"\n"); out.flush()

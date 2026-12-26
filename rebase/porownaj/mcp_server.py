"""Serwer MCP (stdio, bez bibliotek): prawdziwa gra i nasz silnik obok siebie. Teleport, to samo auto, zdjęcia, widoki debug, jazda."""
import base64, json, sys, traceback
sys.dont_write_bytecode = True
import most, para, widoki
from most import Blad

P = para.Para()
class Obraz(str): pass                                     # ścieżka pliku, który ma pójść w odpowiedzi jako obraz

def f(v, n=2): return " ".join(f"{x:.{n}f}" for x in v)
def stan():
    out = []
    if not most.running(): out.append("Gra: nie działa (narzędzie wlacz_gre).")
    else:
        try:
            s = P.state(); out.append(f"Gra: {'Shift nad mapą, gracz bez auta' if 'car' not in s else 'auto ' + s['car'] + ', środek masy ' + f(P.body()['pose'][9:12]) + ', kierunek ' + s['heading'][:6] + ', prędkość ' + s['speed'][:5] + ' m/s'}; nastrój {P.lua('return DSF.nastroj()')}; {P.ruch()}")
        except Blad as e: out.append(f"Gra: działa, ale {e}")
    if P.silnik: s = P.ours("where"); out.append(f"Nasz silnik: {s['name']} (auto {s['car']:.0f}, wersja {s['body']:.0f}, lakier {s['paint']:.0f}), środek masy {f(s['pose'][9:12])}, kierunek {s['heading']:.1f}; styl {P.style}")
    else: out.append("Nasz silnik: włączy się sam przy pierwszym poleceniu.")
    return "\n".join(out)
def wlacz_gre():
    log = []; note = most.enter(say=log.append); return "\n".join([note, *log, "Gra jest w mieście."])
def auto(auto="62", wersja=0, lakier=0):
    if not str(auto).isdigit():
        hits = {k: v for k, v in P.cars().items() if str(auto).lower() in v.lower()}; exact = [k for k, v in hits.items() if v.lower() == str(auto).lower()]
        if len(exact) != 1 and len(hits) != 1: return "Pasuje: " + "; ".join(f"{k} {v}" for k, v in hits.items()) if hits else f"Nie ma auta „{auto}”. Bez argumentów narzędzie auta pokaże listę."
        auto = (exact or list(hits))[0]
    P.ours("where"); name = P.auto(int(auto), int(wersja), int(lakier)); return f"Oba programy: {name} (id {auto})."
def auta(nazwa=""): return "\n".join(f"{k} {v}" for k, v in P.cars().items() if nazwa.lower() in v.lower()) or "Brak."
def teleport(x=None, z=None, kierunek=None, y=None, z_okna=False):
    if z_okna: car, (x, y, z, kierunek) = P.window(); P.auto(*car)
    elif (x is None) != (z is None): raise Blad("Podaj x i z razem albo wcale.")
    elif x is not None and kierunek is None: kierunek = 0
    r = P.place(x, y, z, kierunek); return f"Gra: {f(r['gra'], 3)}\nNasz silnik: {f(r['nasz'], 3)}\nRóżnica: {r['roznica_m'] * 1000:.2f} mm"
def zdjecia(widoki_=("obraz",), kamera=None, styl=None, nazwa="para", konsola=False):
    P.konsola = bool(konsola)
    if styl: P.style = styl
    if not str(nazwa).replace("-", "").replace("_", "").isalnum(): raise Blad("Nazwa pliku: litery, cyfry, - i _.")
    if kamera and len(kamera) != 7: raise Blad("Kamera: 7 liczb (skąd x y z, kierunek x y z, pionowe pole widzenia w stopniach).")
    path, n = P.shoot(tuple(widoki_), kamera, name=nazwa); return [Obraz(path), "\n".join([path, "Różnica nasz - gra (0-1):", *(f"{k}: średnio {v['srednia']:+.4f}, błąd {v['rozrzut']:.4f}" for k, v in n.items())])]
def jazda(proba="prosto", plan=None):
    if plan:                                               # odcinki [ile sekund, gaz, hamulec, kierownica, ręczny]
        ends, t = [], 0.
        for o in plan:
            if len(o) != 5 or not 0 < o[0] <= 30: raise Blad("Odcinek planu: [sekundy, gaz 0-1, hamulec 0-1, kierownica -1..1, ręczny 0/1].")
            t += o[0]; ends.append((t, tuple(o[1:])))
        if t > 60: raise Blad("Plan najwyżej na 60 s.")
        proba = "wlasna"; para.TESTY[proba] = (t, lambda s: next((v for e, v in ends if s < e - 1e-9), ends[-1][1]))
    rows = P.drive(proba); return para.table(rows)
def nasz_silnik(polecenie): return json.dumps(P.ours(polecenie), ensure_ascii=False)
def lua_gry(kod): return P.lua(kod)

S, N, I, B = ({"type": t} for t in ("string", "number", "integer", "boolean"))
TOOLS = {
    "stan": ("Czy gra działa i gdzie stoją oba auta.", {}, [], stan),
    "wlacz_gre": ("Kopia zapisów, start gry i wejście do miasta z pominięciem menu, bez klawiatury (ok. 1 min).", {}, [], wlacz_gre),
    "zamknij_gre": ("Zamyka grę.", {}, [], most.stop),
    "auta": ("Lista aut: numer i nazwa.", {"nazwa": S}, [], auta),
    "auto": ("To samo auto w grze i w naszym silniku.", {"auto": {**S, "description": "numer albo fragment nazwy"}, "wersja": {**I, "description": "wersja nadwozia, tylko nasz silnik"}, "lakier": I}, ["auto"], auto),
    "teleport": ("Oba auta w to samo miejsce, naprawione i zatrzymane. Bez liczb: gra tam, gdzie stoi nasze auto.", {"x": N, "z": N, "kierunek": {**N, "description": "stopnie, przód = (sin, cos)"}, "y": {**N, "description": "wysokość; bez niej najwyższa ulica w tym punkcie"},
                 "z_okna": {**B, "description": "miejsce i auto z okna naszego silnika, zapamiętane klawiszem F12"}}, [], teleport),
    "zdjecia": ("Ta sama klatka z gry i z naszego silnika, wiersz na widok: gra, nasz, różnica. Widoki: " + "; ".join(f"{k} ({v[0]})" for k, v in widoki.WIDOKI.items()) + ".",
                {"widoki": {"type": "array", "items": {**S, "enum": list(widoki.WIDOKI)}}, "kamera": {"type": "array", "items": N, "description": "skąd x y z, kierunek x y z, pionowe pole widzenia w stopniach; bez tego kamera gry"},
                 "styl": {**S, "description": "wygląd naszego silnika, np. look=original albo look=modern; zostaje na następne zdjęcia"}, "nazwa": {**S, "description": "nazwa pliku w porownaj/out"}, "konsola": {**B, "description": "obraz z konsoli (tabela barw, ziarno, ramka) w obu programach; w grze most podstawia go tylko na czas zdjęcia"}}, [], zdjecia),
    "jazda": ("Ten sam gaz, hamulec i skręt w obu programach, porównanie co ok. 0,5 s. Przed tym zrób teleport.", {"proba": {**S, "enum": list(para.TESTY)}, "plan": {"type": "array", "items": {"type": "array", "items": N}, "description": "własny: odcinki [sekundy, gaz, hamulec, kierownica -1..1, ręczny 0/1]"}}, [], jazda),
    "ruch": ("Włącza i wyłącza w grze auta na ulicach, przechodniów i pościgi policji (pościgi są domyślnie wyłączone).", {"auta": B, "przechodnie": B, "poscigi": B}, [], P.ruch),
    "nasz_silnik": ("Polecenie wprost do naszego silnika, opis w rebase/m6/src/remote.rs.", {"polecenie": S}, ["polecenie"], nasz_silnik),
    "lua_gry": ("Kod Lua wykonany w działającej grze, zwraca wartość return.", {"kod": S}, ["kod"], lua_gry),
}
READ = {"stan", "auta"}

def handle(m):
    k, p = m.get("method"), m.get("params") or {}
    if k == "initialize": return {"protocolVersion": p.get("protocolVersion", "2025-06-18"), "capabilities": {"tools": {}}, "serverInfo": {"name": "dsf-para", "version": "1"}}
    if k == "ping": return {}
    if k == "tools/list": return {"tools": [{"name": n, "description": d, "inputSchema": {"type": "object", "properties": a, "required": r}, "annotations": {"readOnlyHint": n in READ}} for n, (d, a, r, _) in TOOLS.items()]}
    if k == "tools/call":
        try:
            a = dict(p.get("arguments") or {})
            if p["name"] == "zdjecia" and "widoki" in a: a["widoki_"] = a.pop("widoki")
            got, bad = TOOLS[p["name"]][3](**a), False
        except (ValueError, KeyError, TypeError, OSError) as e: got, bad = f"Błąd: {e}", True
        except Exception: got, bad = traceback.format_exc(), True
        out = []
        for x in got if isinstance(got, list) else [got]:
            if isinstance(x, Obraz):
                with open(x, "rb") as h: out.append({"type": "image", "data": base64.b64encode(h.read()).decode(), "mimeType": "image/jpeg"})
            else: out.append({"type": "text", "text": str(x)})
        return {"content": out, "isError": bad}
    raise LookupError(k)

if __name__ == "__main__":
    out = sys.stdout.buffer; sys.stdout = sys.stderr       # stdout tylko dla protokołu
    try:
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
    finally: P.close()

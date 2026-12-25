"""Serwer MCP (stdio, bez bibliotek) do x32dbg: podłączenie do gry, breakpointy, pamięć, log.

Rozmawia z wtyczką dsf_mcp.dp32 (mostek.cpp, build.ps1) przez lokalny potok, bez portu sieciowego.
Liczby w poleceniach i wyrażeniach x32dbg są szesnastkowe. Test bez gry: python test.py
"""
import contextlib, glob, json, os, struct, subprocess, sys, threading, time, traceback
sys.dont_write_bytecode = True
GRA = os.environ.get("DSF_PROCES", "Driver")   # test podaje własny program: x32dbg pamięta breakpointy według nazwy pliku
DBG = os.path.join(os.environ.get("X64DBG_DIR") or os.path.join(os.path.expanduser("~"), "x64dbg"), "release", "x32")
EXE, LOGI = os.path.join(DBG, "x32dbg.exe"), os.path.join(DBG, "dsf-log", GRA)
PIPE = r"\\.\pipe\dsf-x32dbg"
PIERWSZY = 25   # s; Driver.exe startuje dwa razy, pierwszy proces znika po ok. 20 s

class Brak(ValueError): pass

def zapytaj(q, limit=20):
    wynik = {}
    def praca():
        try:
            for _ in range(100):   # potok przyjmuje jedno połączenie naraz
                try: f = open(PIPE, "r+b", buffering=0); break
                except FileNotFoundError: wynik["blad"] = Brak("x32dbg nie jest włączony albo nie ma wtyczki dsf_mcp (build.ps1)."); return
                except OSError: time.sleep(.02)
            else: wynik["blad"] = ValueError("Potok x32dbg jest zajęty."); return
            with f:
                b = q.encode(); f.write(struct.pack("<I", len(b)) + b)
                def czytaj(n):
                    o = b""
                    while len(o) < n:
                        k = f.read(n - len(o))
                        if not k: raise ValueError("x32dbg przerwał odpowiedź.")
                        o += k
                    return o
                wynik["o"] = czytaj(struct.unpack("<I", czytaj(4))[0]).decode("utf-8", "replace")
        except Exception as e: wynik["blad"] = e
    t = threading.Thread(target=praca, daemon=True); t.start(); t.join(limit)
    if t.is_alive(): raise ValueError(f"x32dbg nie odpowiada od {limit} s.")
    if "blad" in wynik: raise wynik["blad"]
    if wynik["o"][0] != "+": raise ValueError(wynik["o"][1:])
    return wynik["o"][1:]

def cmd(c): zapytaj("cmd " + c)
def stan(): return dict(l.split("=", 1) for l in zapytaj("stan").splitlines())
def czekaj(warunek, sekundy):
    koniec = time.time() + sekundy
    while time.time() < koniec:
        if warunek(stan()): return True
        time.sleep(.1)
    return False
def adres(a): return zapytaj(f"eval {a}")
def podlaczony():
    s = stan()
    if s["podlaczony"] != "1": raise ValueError("x32dbg nie jest podłączony do gry. Użyj narzędzia podlacz.")
    return s

def lista_bp(): return [l.split("\t") for l in zapytaj("bp").splitlines()]   # adres, rodzaj, włączony, trafienia, nazwa, warunek, log
def pauza():
    """Najpierw przez włączone breakpointy: przy trafianym bez przerwy wątek z DebugBreakProcess nie dochodzi do głosu."""
    b = [(x[0], "bpcond" if x[1] == "wykonanie" else "bphwcond", x[5][8:].replace('"', '\\"')) for x in lista_bp() if x[2] == "wlaczony" and x[1] != "pamiec"]
    try:
        for a, k, _ in b: cmd(f'{k} {a}, "1"')
        if b and czekaj(lambda s: s["dziala"] == "0", .5): return
    finally:
        for a, k, w in b: cmd(f'{k} {a}, "{w}"' if w else f"{k} {a}")
    if stan()["dziala"] == "0": return
    zapytaj("pauza")
    if not czekaj(lambda s: s["dziala"] == "0", 10): raise ValueError("Program nie zatrzymał się w 10 s.")

@contextlib.contextmanager
def w_pauzie():
    """Breakpointy zmieniane w biegu mogą zostać w rejestrach któregoś wątku i po odłączeniu wywalić grę."""
    dzialal = podlaczony()["dziala"] == "1"
    if dzialal: pauza()
    try: yield
    finally:
        if dzialal: cmd("run"); czekaj(lambda s: s["dziala"] == "1", 5)

def procesy():
    """[(wiek w s, pid, ścieżka)], najnowszy pierwszy"""
    r = subprocess.run(["powershell", "-NoProfile", "-Command", "Get-Process -Name '" + GRA + "' -ErrorAction SilentlyContinue | ForEach-Object { '{0}|{1}|{2}' -f [int]((Get-Date) - $_.StartTime).TotalSeconds, $_.Id, $_.Path }"],
                       capture_output=True, stdin=subprocess.DEVNULL, timeout=20)
    w = [l.strip().split("|") for l in r.stdout.decode("utf-8", "replace").splitlines() if l.count("|") == 2]
    return sorted((int(a), int(b), c) for a, b, c in w)

def opis_stanu():
    s = stan()
    if s["podlaczony"] != "1":
        return "x32dbg działa, ale nie jest podłączony.\n" + ("\n".join(f"Driver.exe pid {p}, działa {w} s, {c}" for w, p, c in procesy()) or "Driver.exe nie działa.")
    o = f"podłączony do pid {s['pid']}, " + ("program działa" if s["dziala"] == "1" else "program ZATRZYMANY")
    if s["dziala"] != "1": o += "\n" + " ".join(f"{k}={v}" for k, v in s.items() if k.startswith("e")) + "\n" + kod("eip", 3)
    return o

def podlacz(pid=None, wznow=True):
    if pid is None:
        p = procesy()
        if not p: raise ValueError("Driver.exe nie działa. Grę włącza użytkownik.")
        wiek, pid, _ = p[0]
        if wiek < PIERWSZY: raise ValueError(f"Driver.exe (pid {pid}) działa dopiero {wiek} s i może to być pierwszy proces, który zaraz zniknie. Spróbuj za {PIERWSZY - wiek} s.")
    try: s = stan()
    except Brak:
        if not os.path.exists(EXE): raise ValueError(f"Brak {EXE}")
        subprocess.run(["explorer", EXE], stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL)   # przez Eksploratora: x32dbg żyje dalej, gdy ta sesja się skończy, inaczej zabrałby grę ze sobą
        for _ in range(100):
            time.sleep(.2)
            try: s = stan(); break
            except Brak: pass
        else: raise ValueError("x32dbg nie wystartował w 20 s albo nie wczytał wtyczki dsf_mcp.")
    if s["podlaczony"] == "1":
        if int(s["pid"]) == int(pid): return "Już podłączony.\n" + opis_stanu()
        raise ValueError(f"x32dbg jest podłączony do innego procesu (pid {s['pid']}). Najpierw odlacz.")
    zbierz_log(); open(os.path.join(LOGI, "caly.log"), "wb").close()
    cmd(f"attach {int(pid):x}")
    if not czekaj(lambda s: s["podlaczony"] == "1" and int(adres("$pid"), 16) == int(pid), 20): raise ValueError("Podłączenie nie doszło do skutku w 20 s. Zobacz narzędzie log.")
    if stan()["dziala"] == "1": pauza()
    stare = zapytaj("bp"); stare = "\nUWAGA, x32dbg przywrócił breakpointy z poprzedniej sesji:\n" + stare if stare.strip() else ""
    if wznow:
        cmd("run")
        if not czekaj(lambda s: s["dziala"] == "1", 5): return "Podłączony, ale program stoi.\n" + opis_stanu() + stare
    return opis_stanu() + stare

def odlacz():
    """Najpierw zdejmuje breakpointy: zostawiony INT3 wywaliłby grę."""
    s = podlaczony(); usun("wszystkie")
    if zapytaj("bp").strip(): raise ValueError("Nie udało się usunąć wszystkich breakpointów, więc nie odłączam.")
    if s["dziala"] == "0": cmd("run")
    time.sleep(.3)   # niech x32dbg obsłuży trafienia, które już czekały w kolejce
    if stan()["dziala"] == "0": raise ValueError("Program znów stanął, więc nie odłączam.\n" + opis_stanu())
    cmd("detach")
    if not czekaj(lambda s: s["podlaczony"] == "0", 10): raise ValueError("x32dbg dalej jest podłączony.")
    return f"Odłączony od pid {s['pid']}, breakpointy usunięte, program działa dalej."

TYPY = {"wykonanie": None, "zapis": "w", "odczyt_zapis": "r"}
def breakpoint_(adres_, rodzaj="wykonanie", rozmiar=4, log=None, zatrzymaj=None, warunek=None):
    podlaczony()
    if rodzaj not in TYPY: raise ValueError(f"rodzaj: {', '.join(TYPY)}")
    if rozmiar not in (1, 2, 4): raise ValueError("rozmiar: 1, 2 albo 4")
    a = adres(adres_); sprzet = TYPY[rodzaj]
    if sprzet and int(a, 16) % rozmiar: raise ValueError(f"Adres {a} musi się dzielić przez rozmiar {rozmiar}.")
    if zatrzymaj is None: zatrzymaj = log is None and not warunek
    if log is None and not zatrzymaj and not warunek:
        # po zapisie EIP wskazuje następną instrukcję, dlatego dis.prev
        log = ("{p:dis.prev(eip)} {i:dis.prev(eip)} | " + ("float={f:" + a + "} hex={x:[" + a + "]}" if rozmiar == 4 else "bajty={mem;" + str(rozmiar) + "@" + a + "}")) if sprzet else "ecx={p:ecx} | wraca do {p:[esp]}"
    if '"' in (log or "") + str(warunek or ""): raise ValueError('W logu i warunku nie może być znaku ". Użyj narzędzia polecenie.')
    with w_pauzie():
        cmd(f"bphws {a}, {sprzet}, {rozmiar}" if sprzet else f"bp {a}")
        try:
            if log: cmd(f'{"bphwlog" if sprzet else "bplog"} {a}, "[{a}] {log}"')
            if warunek or not zatrzymaj: cmd(f'{"bphwcond" if sprzet else "bpcond"} {a}, "{warunek or 0}"')
        except ValueError: usun(a); raise
    return next((l for l in zapytaj("bp").splitlines() if l.startswith(a)), "Breakpoint nie pojawił się na liście.")

def usun(adres_):
    podlaczony(); a = None if adres_ == "wszystkie" else adres(adres_)
    lista = [x[:2] for x in lista_bp() if a in (None, x[0])]
    if a and not lista: raise ValueError(f"Nie ma breakpointu pod {a}.")
    if lista:
        with w_pauzie():
            for b, r in lista: cmd(("bc " if r == "wykonanie" else "bpmc " if r == "pamiec" else "bphc ") + b)
    return "Zostały:\n" + zapytaj("bp") if zapytaj("bp").strip() else "Nie ma już żadnych breakpointów."

def pamiec(adres_, rozmiar=64, jako="hex"):
    podlaczony(); a = int(adres(adres_), 16); b = bytes.fromhex(zapytaj(f"mem {a:x} {rozmiar:x}")); wzor = {"float": "f", "u32": "I", "i32": "i"}.get(jako)
    if jako != "hex" and not wzor: raise ValueError("jako: hex, float, u32 albo i32")
    if not wzor: return "\n".join(f"{a + i:08X}  {b[i:i + 16].hex(' '):<47}  {''.join(chr(c) if 32 <= c < 127 else '.' for c in b[i:i + 16])}" for i in range(0, len(b), 16))
    v = struct.unpack(f"<{len(b) // 4}{wzor}", b[:len(b) // 4 * 4])
    return "\n".join(f"{a + 4 * i:08X}  " + "  ".join(f"{x:g}" if wzor == "f" else str(x) for x in v[i:i + 4]) for i in range(0, len(v), 4))

def kod(adres_="eip", ile=16): return "\n".join(l.rstrip("\t") for l in zapytaj(f"dis {adres(adres_)} {min(int(ile), 500):x}").splitlines())
def stos():
    if podlaczony()["dziala"] == "1": raise ValueError("Program działa. Stos wywołań widać dopiero po zatrzymaniu.")
    return zapytaj("stos") or "Pusty stos wywołań."

RUCH = {"dalej": "run", "pauza": "pause", "krok": "sti", "krok_nad": "sto", "do_wyjscia": "rtr"}
def sterowanie(akcja):
    if akcja not in RUCH: raise ValueError(f"akcja: {', '.join(RUCH)}")
    dziala = podlaczony()["dziala"] == "1"
    if (akcja == "pauza") != dziala: return "Program już " + ("działa." if dziala else "stoi.") if akcja in ("pauza", "dalej") else "Najpierw zatrzymaj program (pauza)."
    if akcja == "pauza": pauza(); return opis_stanu()
    cmd(RUCH[akcja]); czekaj(lambda s: s["dziala"] == ("1" if akcja == "dalej" else "0") or s["podlaczony"] == "0", 10)
    return opis_stanu()

def zbierz_log():
    """x32dbg otwiera plik logu na wyłączność. Dlatego dostaje nowy plik, a poprzednie są wtedy zamknięte i można je przeczytać."""
    os.makedirs(LOGI, exist_ok=True); nowy = os.path.join(LOGI, f"czesc-{time.time_ns()}.log"); zapytaj("log " + nowy); b = b""
    for _ in range(50):
        if os.path.exists(nowy): break
        time.sleep(.05)
    else: raise ValueError("x32dbg nie otworzył nowego pliku logu.")
    for f in sorted(glob.glob(os.path.join(LOGI, "czesc-*.log"))):
        if f == nowy: continue
        with open(f, "rb") as h: b += h.read()
        os.remove(f)
    b = b"".join(l for l in b.splitlines(True) if not l.startswith((b"Log will be redirected", b"Log redirection is stopped")))
    with open(os.path.join(LOGI, "caly.log"), "ab") as h: h.write(b)
    return b

def log(zawiera="", limit=100, od_poczatku=False):
    b = zbierz_log()
    if od_poczatku:
        with open(os.path.join(LOGI, "caly.log"), "rb") as f: b = f.read()
    l = [x for x in b.decode("utf-8-sig", "replace").splitlines() if x.strip() and zawiera.lower() in x.lower()]
    return (f"... wcześniej jeszcze {len(l) - limit} linii\n" if len(l) > limit else "") + "\n".join(l[-limit:]) or "Nic nowego w logu."

def polecenie(tekst): podlaczony(); cmd(tekst); return "Wykonane.\n" + opis_stanu()

S, I, B = {"type": "string"}, {"type": "integer"}, {"type": "boolean"}
A = {"type": "string", "description": "adres z Ghidry (np. 0x8C0DF0) albo wyrażenie x32dbg (np. [esp], ecx+C8); liczby szesnastkowe"}
TOOLS = {   # nazwa: (opis, argumenty, wymagane, funkcja, tylko odczyt)
    "stan": ("Czy x32dbg jest podłączony i czy program działa; po zatrzymaniu rejestry i najbliższe instrukcje.", {}, [], opis_stanu, True),
    "podlacz": ("Włącza x32dbg, jeśli trzeba, i podłącza go do właściwego (drugiego) procesu Driver.exe. Gra staje na chwilę i rusza dalej.", {"pid": I, "wznow": B}, [], podlacz, False),
    "odlacz": ("Usuwa breakpointy i odłącza x32dbg; gra działa dalej. Zawsze przed zamknięciem x32dbg.", {}, [], odlacz, False),
    "breakpoint": ("Ustawia breakpoint. Rodzaj zapis = sprzętowy, „kto to zapisuje” (najwyżej 4 naraz). Z log albo zatrzymaj=false tylko zapisuje trafienia i nie zatrzymuje gry, ale każde trafienie ją spowalnia: unikaj funkcji wołanych tysiące razy na sekundę.",
                   {"adres": A, "rodzaj": {"type": "string", "enum": list(TYPY)}, "rozmiar": {"type": "integer", "enum": [1, 2, 4]}, "log": {"type": "string", "description": "format x32dbg, np. gaz={f:ecx+C8} (float pod adresem) albo eax={eax}"},
                    "zatrzymaj": B, "warunek": {"type": "string", "description": "zatrzymaj tylko wtedy, np. ecx==12345678"}}, ["adres"], lambda adres, **k: breakpoint_(adres, **k), False),
    "breakpointy": ("Lista breakpointów z liczbą trafień.", {}, [], lambda: (podlaczony(), zapytaj("bp") or "Brak breakpointów.")[1], True),
    "usun": ("Usuwa breakpoint pod adresem albo „wszystkie”.", {"adres": A}, ["adres"], lambda adres: usun(adres), False),
    "pamiec": ("Pamięć działającej gry.", {"adres": A, "rozmiar": {"type": "integer", "description": "bajty, dziesiętnie; najwyżej 65536"}, "jako": {"type": "string", "enum": ["hex", "float", "u32", "i32"]}}, ["adres"], lambda adres, **k: pamiec(adres, **k), True),
    "asembler": ("Asembler z pamięci gry (z modami, które podmieniły kod).", {"adres": A, "ile": I}, [], lambda adres="eip", ile=16: (podlaczony(), kod(adres, ile))[1], True),
    "stos": ("Stos wywołań po zatrzymaniu.", {}, [], stos, True),
    "sterowanie": ("dalej, pauza, krok, krok_nad, do_wyjscia. Po pauzie rejestry są z wątku pomocniczego; rejestry gry widać po trafieniu w breakpoint.", {"akcja": {"type": "string", "enum": list(RUCH)}}, ["akcja"], sterowanie, False),
    "log": ("Nowe linie z logu x32dbg, w tym z breakpointów logujących.", {"zawiera": S, "limit": I, "od_poczatku": B}, [], log, True),
    "polecenie": ("Dowolne polecenie x32dbg, gdy brakuje narzędzia. Może zmienić pamięć gry.", {"tekst": S}, ["tekst"], polecenie, False),
}

def handle(m):
    k, p = m.get("method"), m.get("params") or {}
    if k == "initialize":
        return {"protocolVersion": p.get("protocolVersion", "2025-06-18"), "capabilities": {"tools": {}}, "serverInfo": {"name": "x32dbg", "version": "1"}}
    if k == "ping": return {}
    if k == "tools/list":
        return {"tools": [{"name": n, "description": d, "inputSchema": {"type": "object", "properties": a, "required": r}, "annotations": {"readOnlyHint": ro}} for n, (d, a, r, _, ro) in TOOLS.items()]}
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

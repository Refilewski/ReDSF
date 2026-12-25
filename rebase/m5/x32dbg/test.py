"""Test serwera MCP x32dbg bez gry, na programie cel.cpp. Ok. 60 s, na chwilę otwiera okno x32dbg."""
import ctypes, glob, json, os, shutil, struct, subprocess, sys, tempfile, time
sys.dont_write_bytecode = True
os.environ["DSF_PROCES"] = "dsf-cel"
import mcp_server as m
TU = os.path.dirname(os.path.abspath(__file__)); k32 = ctypes.WinDLL("kernel32"); k32.OpenProcess.restype = k32.OpenThread.restype = k32.CreateToolhelp32Snapshot.restype = ctypes.c_void_p
CC = os.path.join(os.environ["ProgramFiles"], "Windhawk", "Compiler", "bin", "clang++.exe"); bledy = 0

def ok(nazwa, warunek, opis=""):
    global bledy; bledy += not warunek
    print(("OK    " if warunek else "PADŁ  ") + nazwa + ("" if warunek else "\n" + str(opis)), flush=True)
    if bledy == 4: raise SystemExit("Za dużo błędów, przerywam.")

def debuggery():
    w = subprocess.run(["tasklist", "/FI", "IMAGENAME eq x32dbg.exe", "/FO", "CSV", "/NH"], capture_output=True).stdout.decode("ascii", "replace")
    return [int(l.split('","')[1]) for l in w.splitlines() if l.startswith('"x32dbg')]
if debuggery(): sys.exit("x32dbg jest otwarty. Zamknij go przed testem.")

srv = subprocess.Popen([sys.executable, os.path.join(TU, "mcp_server.py")], stdin=subprocess.PIPE, stdout=subprocess.PIPE); nr = 0
def rpc(metoda, **p):
    global nr; nr += 1
    srv.stdin.write(json.dumps({"jsonrpc": "2.0", "id": nr, "method": metoda, "params": p}).encode() + b"\n"); srv.stdin.flush()
    return json.loads(srv.stdout.readline())["result"]
def n(nazwa, **a):
    r = rpc("tools/call", name=nazwa, arguments=a); return r["content"][0]["text"], r["isError"]
def sprzataj():
    for f in glob.glob(os.path.join(m.DBG, "db", "dsf-cel.exe.*")): os.remove(f)
    shutil.rmtree(m.LOGI, ignore_errors=True)
def cel(exe):
    p = subprocess.Popen([exe], stdout=subprocess.PIPE); return p, [int(x, 16) for x in p.stdout.readline().split()], time.time()
def czytaj(p, a, f="i"):
    """odczyt pamięci z pominięciem x32dbg"""
    h = ctypes.c_void_p(k32.OpenProcess(0x10, False, p.pid)); b = ctypes.create_string_buffer(4)
    if not k32.ReadProcessMemory(h, ctypes.c_void_p(a), b, 4, None): raise OSError("ReadProcessMemory")
    k32.CloseHandle(h); return struct.unpack("<" + f, b.raw)[0]
class Watek(ctypes.Structure): _fields_ = [(x, ctypes.c_uint32) for x in ("size", "uzycie", "tid", "pid", "a", "b", "c")]
def slady(p, kod):
    """po odłączeniu: niezerowe rejestry DR7 wątków i zmienione bajty kodu"""
    o = [f"kod {a:X}" for a, b in kod.items() if czytaj(p, a) != b]; s = ctypes.c_void_p(k32.CreateToolhelp32Snapshot(4, 0)); w = Watek(size=28); jest = k32.Thread32First(s, ctypes.byref(w)); ile = 0
    while jest:
        if w.pid == p.pid:
            h = ctypes.c_void_p(k32.OpenThread(0x4A, False, w.tid)); c = (ctypes.c_uint32 * 179)(0x10010)   # WOW64_CONTEXT, same rejestry debugowania
            k32.Wow64SuspendThread(h)
            if k32.Wow64GetThreadContext(h, c): ile += 1; o += [f"wątek {w.tid} DR7={c[6]:X}"] if c[6] & 0xFF else []
            k32.ResumeThread(h); k32.CloseHandle(h)
        jest = k32.Thread32Next(s, ctypes.byref(w))
    k32.CloseHandle(s); return o if ile >= 4 else o + [f"odczytano tylko {ile} wątków"]
def idzie(p, a): x = czytaj(p, a); time.sleep(.6); return czytaj(p, a) > x

with tempfile.TemporaryDirectory(prefix="dsf-x32dbg-", ignore_cleanup_errors=True) as tmp:
    exe = os.path.join(tmp, "dsf-cel.exe"); sprzataj(); p = None
    subprocess.run([CC, "--target=i686-w64-windows-gnu", "-O1", "-static", "-Wl,--image-base=0x400000", "-Wl,--disable-dynamicbase", "-o", exe, os.path.join(TU, "cel.cpp")], check=True)
    try:
        ok("lista narzędzi", len(rpc("tools/list")["tools"]) == len(m.TOOLS)); rpc("initialize")
        t, e = n("stan"); ok("stan bez x32dbg to czytelny błąd", e and "nie jest włączony" in t, t)
        t, e = n("podlacz"); ok("podłączenie bez gry odmawia", e and "nie działa" in t, t)
        p, (krok, licznik, predkosc, wyjatki, czesto), start = cel(exe); A = f"{krok:08X}"; kod = {a: czytaj(p, a) for a in (krok, czesto)}
        t, e = n("podlacz"); ok("świeży proces odrzucony", e and "pierwszy proces" in t, t)
        t, e = n("podlacz", pid=p.pid); ok("podłączenie, program jedzie dalej", not e and "program działa" in t and idzie(p, licznik), t)
        t, e = n("asembler", adres=A, ile=4); ok("asembler pod adresem bez przeliczania", not e and t.startswith(A) and "mov" in t, t)
        t, e = n("pamiec", adres=hex(predkosc), rozmiar=4, jako="float"); ok("pamięć jako float", not e and abs(float(t.split()[1]) - czytaj(p, predkosc, "f")) < 5, t)
        t, e = n("breakpoint", adres=hex(krok), log="n={d:[esp+4]}"); ok("breakpoint logujący ustawiony", not e and A in t, t)
        t1, e = n("breakpoint", adres=hex(predkosc), rodzaj="zapis", zatrzymaj=False); ok("sprzętowy na zapis ustawiony", not e and "zapis" in t1, t1)
        w = czytaj(p, wyjatki); szedl = idzie(p, licznik); time.sleep(2); t, _ = n("log", limit=400)
        a = [l for l in t.splitlines() if f"[{A}] n=" in l]; z = [l for l in t.splitlines() if f"[{predkosc:08X}]" in l]
        ok("log bez zatrzymania", szedl and len(a) > 10 and int(a[-1].split("n=")[1]) > int(a[0].split("n=")[1]), t[-600:])
        ok("widać, kto zapisuje", len(z) > 10 and any(s in z[-1] for s in ("movss", "fstp", "mov")) and krok <= int(z[-1].split("] ")[1].split()[0], 16) < krok + 0x40 and "float=" in z[-1], z[-3:] or t[-600:])
        print("      przykład: " + (z[-1] if z else "-"))
        t, _ = n("stan"); ok("wyjątki programu go nie zatrzymują", czytaj(p, wyjatki) > w and "program działa" in t, t)
        t, e = n("breakpoint", adres=hex(licznik), rodzaj="zapis", rozmiar=3); ok("zły rozmiar odrzucony", e, t)
        t, e = n("breakpoint", adres=hex(licznik + 1), rodzaj="zapis"); ok("niewyrównany adres odrzucony", e, t)
        t, e = n("usun", adres="wszystkie"); ok("usunięcie wszystkich", not e and "Nie ma już" in t, t)
        ile = czytaj(p, licznik) + 20; t, e = n("breakpoint", adres=hex(krok), warunek=f"[esp+4]=={ile:x}"); time.sleep(2.5)
        t, _ = n("stan"); ok("warunek zatrzymuje w dobrym kroku", "ZATRZYMANY" in t and f"eip={A}" in t and czytaj(p, licznik) == ile - 1, t)
        t, e = n("stos"); ok("stos wywołań", not e and len(t.splitlines()) >= 1 and "do " in t, t)
        t, e = n("sterowanie", akcja="krok"); ok("krok", not e and "ZATRZYMANY" in t and f"eip={A}" not in t, t)
        t, e = n("sterowanie", akcja="dalej"); ok("dalej", not e and idzie(p, licznik), t)
        t, e = n("sterowanie", akcja="pauza"); ok("pauza", not e and "ZATRZYMANY" in t and not idzie(p, licznik), t)
        t, e = n("breakpoint", adres=hex(krok)); t, e = n("odlacz"); ok("odłączenie z pauzy i z breakpointem", not e, t)
        ok("program żyje po odłączeniu", p.poll() is None and idzie(p, licznik)); s = slady(p, kod); ok("nie zostały ślady breakpointów", not s, s)
        time.sleep(max(0, m.PIERWSZY + 2 - (time.time() - start)))
        t, e = n("podlacz"); ok("ponowne podłączenie bez podawania pid", not e and f"pid {p.pid}" in t and idzie(p, licznik), t)
        t, e = n("odlacz"); ok("drugie odłączenie", not e and idzie(p, licznik), t)
        zle = ""
        for i in range(8):   # wątek trafia w breakpoint bez przerwy: tu wychodzi INT3 zostawiony przy odłączaniu
            for krok_ in (("podlacz", {"pid": p.pid}), ("breakpoint", {"adres": hex(czesto), "zatrzymaj": False}), ("breakpoint", {"adres": hex(predkosc), "rodzaj": "zapis", "zatrzymaj": False}), ("odlacz", {})):
                t, e = n(krok_[0], **krok_[1]); time.sleep(.15)
                if e or p.poll() is not None: zle = f"próba {i + 1}, {krok_[0]}: {t}, kod programu {p.poll()}"; break
            zle = zle or ", ".join(slady(p, kod))
            if zle: break
        ok("8 odłączeń pod obciążeniem", not zle and idzie(p, licznik), zle)
        t, e = n("podlacz", pid=p.pid); n("breakpoint", adres=hex(czesto), zatrzymaj=False); time.sleep(1); t, _ = n("breakpointy")
        print("      trafień w ok. 1 s: " + t.split("trafienia ")[1].split("\t")[0])
        for d in debuggery(): subprocess.run(["taskkill", "/PID", str(d)], capture_output=True)   # zwykłe zamknięcie okna, jak krzyżykiem
        time.sleep(3); ok("zamknięcie x32dbg nie zabija programu", not e and not debuggery() and p.poll() is None and idzie(p, licznik), f"x32dbg {debuggery()}, kod programu {p.poll()}")
        t, e = n("podlacz", pid=p.pid); ok("ostrzeżenie o przywróconych breakpointach", not e and "przywrócił" in t and f"{czesto:08X}" in t, t)
        t, e = n("odlacz"); s = slady(p, kod); ok("ostatnie odłączenie", not e and not s and idzie(p, licznik), (t, s))
    finally:
        srv.stdin.close()
        for d in debuggery(): subprocess.run(["taskkill", "/F", "/PID", str(d)], capture_output=True)   # przed testem żadnego nie było, więc ten jest nasz
        if p and p.poll() is None: p.kill(); p.wait()
        time.sleep(.5); sprzataj()
print(f"\n{'Wszystko przeszło.' if not bledy else f'Padło: {bledy}'}"); sys.exit(bool(bledy))

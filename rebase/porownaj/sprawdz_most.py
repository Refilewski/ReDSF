"""Test mostu bez gry: bin/obj/test/Driver.exe udaje gre (jej prawdziwe Lua, klatki D3D9)."""
import os, shutil, struct, subprocess, sys, time
import most
most.PIPE += "-test"                                    # gra może działać obok

T = os.path.join(most.HERE, "bin", "obj", "test"); GRA = os.path.join(most.HERE, "..", "..", "Driver San Francisco", "Driver.exe")
g = subprocess.Popen([os.path.join(T, "Driver.exe"), GRA, "40"], stdout=subprocess.PIPE, text=True)
bad = []
def check(name, ok, info=""):
    print(("ok    " if ok else "ZLE   ") + name, info)
    if not ok: bad.append(name)
def fails(f):
    try: return "brak bledu: " + str(f())
    except most.Blad as e: return str(e)
try:
    print(g.stdout.readline().strip())
    for f in ("dsf_most.dll", "podepnij.exe"): shutil.copy(os.path.join(most.HERE, "bin", f), T)
    print(most.attach(20, T)); check("drugie podpięcie nic nie psuje", "juz dziala" in most.attach(5, T))
    time.sleep(.5); s = most.ask(0).decode(); check("gra woła Lua i rysuje", " klatki 0 " not in s and not s.startswith("lua 0"), s)
    check("liczenie", most.lua("return 2+3") == "5"); check("polskie znaki", most.lua("return 'zażółć'") == "zażółć")
    a = float(most.lua("return licznik")); time.sleep(.3); check("dane gry widać i żyją", float(most.lua("return licznik")) > a > 0)
    check("błąd składni", "most:1:" in fails(lambda: most.lua("x = = 2")), fails(lambda: most.lua("x = = 2")))
    check("błąd w działaniu", "nil value" in fails(lambda: most.lua("return brak.pole")), fails(lambda: most.lua("return brak.pole")))
    with open(os.path.join(most.HERE, "gra.lua"), encoding="utf-8") as h: check("gra.lua wczytuje się w Lua gry", most.lua(h.read()) == "ok" and "shift" in most.lua("return DSF.stan()"), most.lua("return DSF.stan()").replace("\n", "; ")[:90])
    t = time.time(); n = 200
    for i in range(n): assert most.lua(f"return {i}") == str(i)
    check("200 poleceń pod rząd", True, f"{(time.time() - t) / n * 1000:.1f} ms jedno")
    spis = most.ask(2).decode(); print(spis, end="")
    check("spis klatki", [l.split(" cel ")[1].split(" ", 1)[1] for l in spis.splitlines()] == [
        "64x64 format 114 probki 0 glebia 0 rysowan 1 trojkatow 2", "320x180 format 113 probki 0 glebia 75 rysowan 20 trojkatow 40", "320x180 format 22 probki 0 glebia 0 rysowan 1 trojkatow 2"])
    pre = os.path.join(T, "zażółć"); print(most.ask(2, f"{pre}\n0 1 -1".encode()).decode(), end="")
    def pixel(name, x, y):
        with open(pre + name, "rb") as h: d = h.read()
        m, w, hh, f, b = struct.unpack_from("<5I", d); assert m == 0x4F465344 and len(d) == 20 + w * hh * b
        return struct.unpack_from({4: "<4B", 8: "<4e"}[b] if f != 114 else "<f", d, 20 + (y * w + x) * b)
    check("cel 16F: kolor i alfa", [round(v, 2) for v in pixel("-1.raw", 2, 2)] == [1, 0, 0, .5], pixel("-1.raw", 2, 2))
    check("cel 16F: tło", [round(v * 255) for v in pixel("-1.raw", 2, 170)] == [0x10, 0x20, 0x30, 0x40]); check("cel R32F", abs(pixel("-0.raw", 9, 9)[0] - .5) < .01)
    check("gotowa klatka", pixel("-klatka.raw", 5, 5)[:3] == (0, 255, 0) and pixel("-klatka.raw", 300, 170)[:3] == (255, 0, 0))
    check("zły przebieg", "nie bylo" in fails(lambda: most.ask(2, f"{pre}\n9".encode())))
    most.ask(3, b"".join(struct.pack("<3fI", i / 10, 0, float("nan") if i < 5 else .25, 0) for i in range(10))); time.sleep(.6)
    sl = most.ask(4); r = [struct.unpack_from("<24f", sl, 96 * i) for i in range(len(sl) // 96)]
    check("plan jazdy: 10 kroków pod rząd", len(r) == 10 and all(r[i + 1][12] - r[i][12] == 1 for i in range(9)) and r[9][3] == .25 and abs(r[9][7] - .9) < 1e-6)
    check("bryła auta gracza", len(most.ask(6)) == 96)
    os.utime(os.path.join(T, "dsf_most.dll")); most.lua("slad_testu = 7"); out = most.attach(5, T); s = most.ask(0).decode()
    check("wymiana mostu bez restartu gry", "nowa wersje" in out and most.lua("return slad_testu") == "7" and "lua 0 " not in s and len(most.ask(2).decode().splitlines()) == 3, s[:60])
    most.ask(3, struct.pack("<3fI", 1, 0, 0, 0) * 5); time.sleep(.4); check("plan jazdy po wymianie", len(most.ask(4)) == 5 * 96)
    most.lua("koniec = true"); out, _ = g.communicate(timeout=20); print(out, end=""); check("program testowy skończył bez błędu", g.returncode == 0 and "OK" in out)
except most.Blad as e: bad.append(str(e)); print("ZLE  ", e)
finally:
    if bad: time.sleep(.5)
    if g.poll() is None: g.kill()
    if bad: print(g.stdout.read(), end="")
sys.exit(1 if bad else 0)

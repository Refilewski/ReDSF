"""Test serwera MCP na logu z build.ps1 (bez gry): python check_mcp.py"""
import json, os, subprocess, sys
here = os.path.dirname(os.path.abspath(__file__)); sys.stdout.reconfigure(encoding="utf-8")
calls = [("sesje", {}), ("podsumowanie", {}), ("przebieg", {"pola": ["predkosc", "x", "gaz_ster", "ctl:0xD8", "obj:0x13F0:I", "obj0:0x13F0:I"], "co_ile": 200}),
         ("zdarzenia", {}), ("parametry", {"numery": [0, 1]}), ("pola", {}), ("asembler", {"adres": "0x8C0DF0", "dlugosc": "0x10"}),
         ("odwolania", {"adres": "0x8C0DF0"}), ("przebieg", {"pola": ["bzdura"]}), ("przebieg", {"pola": ["obj:0x1400"]}), ("podsumowanie", {"sesja": "../../nie_ma"})]
msgs = [{"id": 0, "method": "initialize", "params": {"protocolVersion": "2025-06-18"}}, {"method": "notifications/initialized"}, {"id": 1, "method": "tools/list"}]
msgs += [{"id": 2 + i, "method": "tools/call", "params": {"name": n, "arguments": a}} for i, (n, a) in enumerate(calls)] + [{"id": 99, "method": "nie/ma"}]
r = subprocess.run([sys.executable, os.path.join(here, "mcp_server.py")], input="".join(json.dumps({"jsonrpc": "2.0", **m}) + "\n" for m in msgs).encode(),
                   capture_output=True, timeout=60, env={**os.environ, "DSF_LOGS": os.path.join(here, "bin", "obj", "test", "logs")})
a = {m["id"]: m for m in map(json.loads, r.stdout.splitlines())}
if "-v" in sys.argv:
    for i, (n, q) in enumerate(calls): print(f"== {n} {q}\n{a[2 + i]['result']['content'][0]['text'][:1500]}")
print(r.stderr.decode("utf-8", "replace"), end="")
text = lambda i: a[2 + i]["result"]["content"][0]["text"]
assert len(a) == len(msgs) - 1 and len(a[1]["result"]["tools"]) == 8 and a[99]["error"]["code"] == -32601
assert [a[2 + i]["result"]["isError"] for i in range(len(calls))] == [False] * 8 + [True] * 3
assert "auto gracza 1500" in text(1) and "inne auta 501" in text(1), "zła liczba rekordów"
assert "p0 = 1724" in text(4) and "0x8c4840" not in text(7) and "call" in text(7)
row = [l.split("\t") for l in text(2).splitlines() if l[0].isdigit()]
assert all(int(x[6]) == int(x[0]) + 1 and int(x[7]) == int(x[0]) for x in row), "stan przed/po kroku"
assert "dsf_logger.dll" in text(3), "brak zdarzenia pliku"
# proby na sztucznym przebiegu: postoj, rozpedzanie 10 m/s2, 2 s stalej jazdy, hamowanie 20 m/s2; hamowanie liczy sie od zejscia ponizej 60 mph
os.environ["DSF_LOGS"] = here; sys.path.insert(0, here); import dsflog
v = [0.0] * 10; z = [0.0]
while v[-1] < 30: v.append(v[-1] + .4)
v += [v[-1]] * 50
while v[-1] > 0: v.append(max(0, v[-1] - .8))
for s in v[1:]: z.append(z[-1] + s * .04)
class Fake:
    def column(self, n): return {"t": [i * .04 for i in range(len(v))], "wprzod": [3.6 * s for s in v], "gaz_ster": [1.0] * len(v), "x": [0.0] * len(v), "z": z}[n]
got = dsflog.tries(Fake()); print("\n".join(got))
assert len(got) == 2 and "w 2.76 s" in got[0] and "hamowanie z 98 km/h: 18.0 m" in got[1], "proby"
car = os.path.join(dsflog.CARS, "62.js")
if os.path.exists(car):
    p = [0.0] * 608
    for i, x in dsflog.car_params(car)[1].items(): p[i] = x
    print(dsflog.car_name(p)); assert dsflog.car_name(p).startswith("id 62"), "rozpoznanie auta"
print("OK")

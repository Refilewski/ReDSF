"""Test serwera MCP: python sprawdz_mcp.py (bez gry, sam protokół) albo python sprawdz_mcp.py gra (gra stoi w mieście, ok. 1 min)."""
import base64, json, os, subprocess, sys, time
here = os.path.dirname(os.path.abspath(__file__)); sys.stdout.reconfigure(encoding="utf-8")
p = subprocess.Popen([sys.executable, os.path.join(here, "mcp_server.py")], stdin=subprocess.PIPE, stdout=subprocess.PIPE); n = 0
def ask(method, **params):
    global n; n += 1; p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": n, "method": method, "params": params}).encode() + b"\n"); p.stdin.flush(); return json.loads(p.stdout.readline())
def tool(name, bad=False, **a):
    t = time.time(); r = ask("tools/call", name=name, arguments=a)["result"]; text = "\n".join(c["text"] if c["type"] == "text" else f"[obraz {len(base64.b64decode(c['data'])) // 1024} KB]" for c in r["content"])
    print(f"== {name} {a or ''} {time.time() - t:.1f} s\n{text}", flush=True); assert r["isError"] == bad, name; return text
try:
    assert ask("initialize", protocolVersion="2025-06-18")["result"]["serverInfo"]["name"] == "dsf-para"; tools = [t["name"] for t in ask("tools/list")["result"]["tools"]]; print(", ".join(tools)); assert len(tools) == 11
    assert ask("nie/ma")["error"]["code"] == -32601; tool("brak", bad=True); tool("teleport", bad=True, x=1); assert "62 Dodge Challenger" in tool("auta", nazwa="challenger"); assert "Oba" not in tool("auto", auto="nie ma takiego")
    if "gra" in sys.argv:
        tool("stan"); tool("ruch", auta=False, przechodnie=False); assert "Oba" in tool("auto", auto="173", lakier=2)
        assert float(tool("teleport", x=-320.2, z=1947.9, kierunek=120).split("Różnica: ")[1].split()[0]) < 5; assert "[obraz" in tool("zdjecia", widoki=["obraz", "ao"], nazwa="test-mcp")
        assert "nasz" in tool("jazda", plan=[[1.5, 1, 0, 0, 0], [1, .5, 0, .5, 0]]); tool("jazda", bad=True, plan=[[1, 1]]); tool("nasz_silnik", polecenie="where"); assert tool("lua_gry", kod="return 2+3") == "5"; tool("lua_gry", bad=True, kod="x = = 1"); tool("stan")
    print("OK")
finally: p.stdin.close(); p.wait(15)

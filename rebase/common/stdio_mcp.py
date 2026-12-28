"""A small MCP server and its client over standard input and output, in place of the official SDK and its packages.

    server = Server("name", "What it is for: Claude sees this in every session, so a sentence or two.")

    @server.tool("What it does.", place=STRING)       # one schema for each argument of the function
    def look(place, far=10): ...                      # arguments without a default value are required
    server.run()

A tool returns text or a list of texts and Picture(path). ValueError, KeyError, TypeError and OSError reach the user as a short message.
"""
import base64, inspect, json, os, subprocess, sys, traceback

STRING, NUMBER, INTEGER, BOOLEAN = ({"type": t} for t in ("string", "number", "integer", "boolean"))
def text(about): return {"type": "string", "description": about}
def one_of(*values, kind="string"): return {"type": kind, "enum": list(values)}
def list_of(items, about=None): return {"type": "array", "items": items, **({"description": about} if about else {})}


class Picture(str):
    """Path of a JPEG that goes into the answer as a picture"""


class Server:
    def __init__(self, name, about=""): self.name, self.about, self.tools = name, about, {}

    def tool(self, about, /, *, _name=None, _read=True, **args):
        def add(f):
            has = inspect.signature(f).parameters
            if missing := set(args) ^ set(has): raise TypeError(f"{f.__name__}: arguments and schemas differ: {', '.join(missing)}")
            name = _name or f.__name__
            self.tools[name] = f, {"name": name, "description": about, "annotations": {"readOnlyHint": _read}, "inputSchema":
                {"type": "object", "properties": args, "required": [k for k, p in has.items() if p.default is p.empty]}}
            return f
        return add

    def call(self, name, args):
        try:
            if name not in self.tools: raise ValueError(f"no tool {name}")
            got, bad = self.tools[name][0](**args), False
        except (ValueError, KeyError, TypeError, OSError) as e: got, bad = f"Error: {e}", True
        except Exception: got, bad = traceback.format_exc(), True
        return {"content": [self.piece(x) for x in (got if isinstance(got, list) else [got])], "isError": bad}

    @staticmethod
    def piece(x):
        if not isinstance(x, Picture): return {"type": "text", "text": str(x)}
        with open(x, "rb") as f: return {"type": "image", "data": base64.b64encode(f.read()).decode(), "mimeType": "image/jpeg"}

    def answer(self, method, p):
        if method == "initialize": return {"protocolVersion": p.get("protocolVersion", "2025-06-18"), "capabilities": {"tools": {}}, "serverInfo": {"name": self.name, "version": "1"}, **({"instructions": self.about} if self.about else {})}
        if method == "ping": return {}
        if method == "tools/list": return {"tools": [about for _, about in self.tools.values()]}
        if method == "tools/call": return self.call(p["name"], p.get("arguments") or {})
        raise LookupError(method)

    def run(self):
        out, sys.stdout = sys.stdout.buffer, sys.stderr  # stdout is only for the protocol
        for line in sys.stdin.buffer:
            if not line.strip(): continue
            r = {"jsonrpc": "2.0", "id": None}
            try:
                m = json.loads(line)
                if "id" not in m: continue
                r["id"] = m["id"]; r["result"] = self.answer(m.get("method"), m.get("params") or {})
            except json.JSONDecodeError: r["error"] = {"code": -32700, "message": "Bad JSON"}
            except LookupError as e: r["error"] = {"code": -32601, "message": f"Unknown method {e}"}
            out.write(json.dumps(r, ensure_ascii=False).encode() + b"\n"); out.flush()


class Client:
    """Starts a server for a test: with Client(path, NAME="value") as c: c.tool("look", place="here") -> (text, is it an error)"""
    def __init__(self, script, **env):
        self.p = subprocess.Popen([sys.executable, str(script)], stdin=subprocess.PIPE, stdout=subprocess.PIPE, env={**os.environ, **env}); self.n = 0
        assert self.ask("initialize")["result"]["serverInfo"]; assert self.ask("no/such")["error"]["code"] == -32601
        self.tools = [t["name"] for t in self.ask("tools/list")["result"]["tools"]]

    def ask(self, method, **params):
        self.n += 1; self.p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": self.n, "method": method, "params": params}).encode() + b"\n"); self.p.stdin.flush()
        r = json.loads(self.p.stdout.readline()); assert r["id"] == self.n; return r

    def tool(self, name, /, **args):
        r = self.ask("tools/call", name=name, arguments=args)["result"]
        return "\n".join(c["text"] if c["type"] == "text" else f"[picture {len(c['data']) * 3 // 4096} KB]" for c in r["content"]), r["isError"]

    def __enter__(self): return self
    def __exit__(self, *_): self.p.stdin.close(); self.p.wait(15)

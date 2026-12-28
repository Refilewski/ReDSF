"""MCP server dsf-physics: recordings of the game's physics. It only reads."""
import sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "common"))
import dsflog
from stdio_mcp import INTEGER, NUMBER, STRING, Server, list_of, text

server = Server("dsf-physics", "How the original game drives, step by step: recordings made with rebase/record.bat."); SESSION = text("name of the session; the newest without it")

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

if __name__ == "__main__": server.run()

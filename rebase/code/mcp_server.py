"""MCP server dsf-code: the program of the game, Driver.exe 1.04, as a database (gamecode.py) and as it runs (live.py)."""
import sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "common"))
import asm, gamecode, live as running, luamap
from stdio_mcp import BOOLEAN, NUMBER, STRING, Server, list_of, text

server = Server("dsf-code", "How Driver.exe does something: find (a word), show (a function or an object), uses (who reads and writes it), path, grep. In the running game: live (values of fields), first_calls (which code an event starts). Names and how to work: docs/code.md.")
WHAT, ADDRESS = "0x7AB5B0, a name printed by these tools (ram.step, C_e2d920.v6)", text("address or name of a function, e.g. 0x8C0DF0 or car.step")
PLACE = text("game (the main object), a part of it (abilities), an object found by its kind (ram), one of several (ram@0x2A010000), or an address; then fields: ram.charge, game+688*+4 (* goes where the pointer leads)")
def number(what):
    a = gamecode.code().address(what)
    if a is None: raise ValueError(f"no function is called {what!r}")
    return a

@server.tool("Everything under a word: our names in Driver.exe, functions for Lua, classes, texts of the program with who uses them, the game's scripts, our documents.", words=text("one word or more, all must fit"), libraries={**BOOLEAN, "description": "also what only other people's libraries hold (network, menus, C library)"})
def find(words, libraries=False): return gamecode.code().find(*words.split(), libraries=libraries)

@server.tool("One page about a thing in Driver.exe. A function: who calls it, readable pseudo-C. An object: its functions and fields. Data: who reads and writes it.", what=text(WHAT + ", an object (vehicle, ram), or game: the map of all parts of the program"), raw={**BOOLEAN, "description": "pseudo-C as Ghidra wrote it"}, whole={**BOOLEAN, "description": "without the limit of 170 lines"})
def show(what, raw=False, whole=False): return gamecode.code().show(what, raw, whole)

@server.tool("Which functions use a thing; with several things those that use all of them. r reads, w writes.", what=list_of(STRING, "ram+0x34 or ram.charge (a field of an object), +0x58 (of any object), p368 (a parameter of a car), 0.08333, 0xF2D998, 0xA67235D2 (id of a sound), HandBrake (a text)"))
def uses(what): return gamecode.code().uses(*what)

@server.tool("The shortest way by calls from one function to another.", start=ADDRESS, end=ADDRESS)
def path(start, end): return gamecode.code().path(start, end)

@server.tool("Lines of the pseudo-C that fit a regular expression.", pattern=STRING, object=text("only functions of this object, in the readable form; without it all functions in the form of Ghidra"))
def grep(pattern, object=None): return gamecode.code().grep(pattern, object)

@server.tool("Assembly of a part of Driver.exe, with the constants and texts it reads and the names of what it calls. For reading a function show is better.", address=ADDRESS, length=text("bytes, 0x100 without it, at most 0x2000"))
def disasm(address, length="0x100"): a = number(address); return gamecode.label("\n".join(asm.dis(a, a + min(int(str(length), 0), 0x2000))), True) or "No code at this address."

@server.tool("Values in the running game under their names; the game is only read, not stopped. With seconds: which fields change meanwhile. With changes: what differs from the last look at the same place (look, let the user do something, look again).",
             place=PLACE, seconds={**NUMBER, "description": "watch so long, up to 50"}, changes=BOOLEAN, size=text("bytes from the place on, when the object is not known"))
def live(place, seconds=0, changes=False, size=None):
    g = running.running(); n = int(str(size), 0) if size else None; return g.watch(place, seconds, n) if seconds else g.since(place, n) if changes else g.show(place, n)

@server.tool("Which instructions write a field of the running game, live: each with its function, how often, some values. The value has to change meanwhile, so let the car drive.", _read=False,
             place=PLACE, seconds={**NUMBER, "description": "up to 50"}, size={**NUMBER, "description": "bytes: 1, 2 or 4"}, reads={**BOOLEAN, "description": "those that read it too"})
def writers(place, seconds=4, size=4, reads=False): return running.writers(place, seconds, size, reads)

@server.tool("Finds the code behind an event in the running game: functions that have run for the first time since the last question. First question: starts it. Second, after some usual driving: the usual ones are put aside. Then the user does the thing and the third answer is its code. Puts one byte into each function until its first call.",
             _read=False, again={**BOOLEAN, "description": "the functions of the last answer wait again: do they run only when it happens?"}, end={**BOOLEAN, "description": "give the game its own code back"},
             libraries={**BOOLEAN, "description": "at the first question: also functions of the network and of the menu library"})
def first_calls(again=False, end=False, libraries=False): return running.first_calls(again, end, libraries)

@server.tool("Finds the scripts behind an event in the running game: lines of the game's Lua that have run for the first time since the last question, by file and function. Asked in the same way as first_calls: start, the usual driving, the thing, the answer. The first look for missions, abilities, menus and activities; first_calls for the program itself.",
             _read=False, again={**BOOLEAN, "description": "the lines of the last answer are told again: do they run only when it happens?"}, end={**BOOLEAN, "description": "stop following"})
def first_lines(again=False, end=False): return running.first_lines(again, end)

@server.tool("Writes down everything that the running game's Lua holds, under the makers' own names: tables, values, hidden variables of functions, functions with their addresses in Driver.exe, objects behind Lua's values. Only reads the memory. Afterwards find and show know it. Once after the game has reached the city is enough.")
def lua_map(): return luamap.write(running.running())

if __name__ == "__main__": server.run()

"""The save of the original game, autosave.dat (19 704 bytes): money, chapter, what is unlocked, statistics, settings. Reads it and never writes.

    python save.py                    the save in Documents, in short
    python save.py <file>             another one
    python save.py <file> <file>      what differs between two
    python save.py --check            the test, on a made-up save

The places come from Driver.exe 1.04 (`profile`, `progress`, `statistics` in ../code/names.txt): 0x507500 fills a new save, 0x505A10 checks one, and each Get... of ProfileSettings reads one field at (place + 0xA4) of the profile, game+0x36C.
"""
import re, struct, sys
from pathlib import Path
HERE = Path(__file__).resolve().parent; sys.path.insert(0, str(HERE.parent / "common"))

SIZE, GUARD, VERSION = 0x4CF8, 0x278A106F, 1
GUARDS = 0, 0x10, 0x18, 0x20, 0xA4, 0x1B00, 0x4764, 0x4B6C, 0x4CA0, 0x4CEC  # the same word before each section
FLAGS = {"cars": ("unlocked", "owned", "new"), "garages": ("unlocked", "owned", "new", "bought"), "abilities": ("unlocked", "owned", "new"), "missions": ("unlocked", "owned", "attempted", "completed", "new"),
         "dares": ("unlocked", "completed", "new"), "challenges": ("unlocked", "owned", "attempted", "completed", "new"), "tokens": ("unlocked", "owned")}
LISTS = {"cars": (0xE0, 304), "garages": (0xA60, 10), "abilities": (0xAB0, 30), "missions": (0xBA0, 180), "dares": (0x1140, 80), "challenges": (0x13C0, 100), "tokens": (0x16E0, 130)}  # pairs (id, flags), an empty one has the id -1; ability = 3 * its number + its level
FIELDS = {"Willpower": (0xA8, "i"), "Chapter": (0xBC, "i"), "Progression": (0xC0, "i"), "NumZapReturns": (0xC4, "i"), "NumRamHits": (0xC8, "i"), "TotalBoostTime": (0xD8, "f"), "GarageVehicle": (0x1AF8, "i"), "StoryModeComplete": (0x1AFC, "b"), "DistanceTravelled": (0x1FD4, "f"),
          "NumNearMisses": (0x2548, "i"), "NumOvertakes": (0x254C, "i"), "NumOncomingOvertakes": (0x2550, "i"), "LongestOvertakeChain": (0x2554, "i"), "NumVehiclesTowed": (0x256C, "i"), "NumZaps": (0x2574, "i"),
          "NumberOfJumps": (0x2BA0, "i"), "TotalJumpDistance": (0x2BA4, "f"), "LongestJumpDistance": (0x2BA8, "f"), "NumVehiclesJumpedOver": (0x2BB4, "i"), "NumRampTruckJumps": (0x2BB8, "i"), "TotalNumDrifts": (0x2BC4, "i"), "TotalDriftDistance": (0x2BC8, "f"),
          "LongestSingleDriftDistance": (0x2BCC, "f"), "NumTimesBoostTriggered": (0x2BD0, "i"), "LongestBoostDuration": (0x2BD4, "f"), "TotalNumMissionAttempts": (0x2E98, "i")}
ONLINE = 0x2D9C, ("MultiplayerProgressionLevel NumMultiplayerGamesWon NumFaceOffsWon NumFaceOffPlays NumTugOfWarWins NumTugOfWarPlays NumTugOfWarCaptures NumBurningRubberWins NumBurningRubberPlays NumRushdownWins NumRushdownPlays NumTagWins NumTagPlays NumTakedownWins NumTakedownPlays "
          "NumTrailBlazerWins NumTrailBlazerPlays NumPureRacerWins NumPureRacePlays NumSprintRacerWins NumSprintRacePlays NumCircuitRacerWins NumCircuitRacePlays NumTeamCircuitRacerWins NumTeamCircuitRacePlays NumCheckpointRushWins NumCheckpointRushPlays NumCoopDarePlays NumCoopDraftRacePlays "
          "NumCoopTeamRacePlays NumCarSwaps NumGatesCrossed NumSuccessfulZapAttacks NumSuccessfulPublicZapAttacks NumPureRaceTopThree NumSprintRaceTopThree NumCircuitRaceTopThree NumTakedownDropOffsReached NumTimesTagged NumTimesRushdownCaptures NumTorchCarries").split()  # one after another, four bytes each


def read(b):
    """{"fields": {name: value}, "cars": {id: {flags}}, ...}"""
    if len(b) != SIZE: raise ValueError(f"a save has {SIZE} bytes, this file has {len(b)}")
    if bad := [hex(a) for a in GUARDS if struct.unpack_from("<I", b, a)[0] != GUARD]: raise ValueError(f"not a save of 1.04, or a damaged one: wrong word at {', '.join(bad)}")
    if (v := struct.unpack_from("<i", b, 0x4CF0)[0]) != VERSION: raise ValueError(f"version {v} of the save, the game wants {VERSION}")
    out = {"settings": {"spoken language": b[4], "language": b[8], "miles": bool(b[0xC] & 1), "subtitles": bool(b[0xC] & 2), "volumes": tuple(b[0x14:0x18]), "mouse": struct.unpack_from("<f", b, 0x4CF4)[0]}}
    out["fields"] = {n: struct.unpack_from("<" + k, b, a)[0] for n, (a, k) in FIELDS.items()} | dict(zip(ONLINE[1], struct.unpack_from(f"<{len(ONLINE[1])}i", b, ONLINE[0])))
    for name, (a, many) in LISTS.items():
        rows = struct.unpack_from(f"<{2 * many}i", b, a); out[name] = {i: {f if f else n for n, f in enumerate(FLAGS[name] + (None,) * 8) if bits >> n & 1} for i, bits in zip(rows[::2], rows[1::2]) if i != -1}
    return out


def said(s, cars={}):
    f = s["fields"]; out = [f"willpower {f['Willpower']}, chapter {f['Chapter']}, story finished: {'yes' if f['StoryModeComplete'] else 'no'}, driven {f['DistanceTravelled']:.0f}"]
    for name in LISTS: rows = s[name].values(); out.append(f"{name}: {len(rows)} known; " + ", ".join(f"{sum(w in r for r in rows)} {w}" for w in FLAGS[name]))
    t = s["settings"]; out.append(f"settings: volumes {' '.join(map(str, t['volumes']))} %, mouse {t['mouse'] * 100:.0f} %, {'miles' if t['miles'] else 'kilometres'}, subtitles {'on' if t['subtitles'] else 'off'}")
    if cars and (own := [cars.get(i, str(i)) for i, r in s["cars"].items() if "owned" in r]): out.append("own cars: " + ", ".join(own))
    return "\n".join(out + ["  " + ", ".join(f"{n} {v:.7g}" for n, v in f.items() if v and n not in ("Willpower", "Chapter", "StoryModeComplete", "DistanceTravelled"))])


def difference(a, b):
    out = [f"{n}: {v} -> {b['settings'][n]}" for n, v in a["settings"].items() if v != b["settings"][n]] + [f"{n}: {v:.7g} -> {b['fields'][n]:.7g}" for n, v in a["fields"].items() if v != b["fields"][n]]
    for name in LISTS: out += [f"{name} {i}: {', '.join(map(str, sorted(a[name].get(i, ()), key=str))) or '-'} -> {', '.join(map(str, sorted(b[name].get(i, ()), key=str))) or '-'}" for i in sorted(a[name].keys() | b[name].keys()) if a[name].get(i) != b[name].get(i)]
    return "\n".join(out) or "the same in everything that is known"


def names():
    """{id: name of the car}, from the table of driversf-forza"""
    t = HERE.parent / "lib/driversf-forza/research/vehicles.tsv"; return {int(w[1]): w[3].split("|")[0] for w in (l.split("\t") for l in t.read_text("utf-8").splitlines()[1:]) if len(w) > 3 and w[1].isdigit()} if t.exists() else {}


def check():
    b = bytearray(SIZE)
    for a in GUARDS: struct.pack_into("<I", b, a, GUARD)
    for a, many in LISTS.values(): struct.pack_into(f"<{2 * many}i", b, a, *(-1, 0) * many)
    struct.pack_into("<i", b, 0x4CF0, VERSION); struct.pack_into("<f", b, 0x4CF4, .25); b[0xC], b[0x14:0x18] = 2, bytes((70, 60, 50, 40)); struct.pack_into("<i", b, 0xA8, 12500); struct.pack_into("<f", b, 0x2BA8, 61.5); struct.pack_into("<i", b, 0x2E3C, 7); struct.pack_into("<4i", b, 0xE0, 130, 3, 266, 5); struct.pack_into("<2i", b, 0xBA0 + 8 * 179, 17, 0b1101); struct.pack_into("<2i", b, 0x16E0, 3, 2)
    s = read(bytes(b)); f = s["fields"]; assert (f["Willpower"], f["LongestJumpDistance"], f["NumTorchCarries"]) == (12500, 61.5, 7) and s["settings"] == {"spoken language": 0, "language": 0, "miles": False, "subtitles": True, "volumes": (70, 60, 50, 40), "mouse": .25}, s
    assert s["cars"] == {130: {"unlocked", "owned"}, 266: {"unlocked", "new"}} and s["missions"] == {17: {"unlocked", "attempted", "completed"}} and s["tokens"] == {3: {"owned"}} and not s["dares"], s
    assert LISTS["tokens"][0] + 8 * 130 == 0x1AF0 and all(LISTS[n][0] + 8 * LISTS[n][1] == LISTS[m][0] for n, m in zip(LISTS, list(LISTS)[1:])), "the lists lie one after another"
    c = bytearray(b); struct.pack_into("<i", c, 0xA8, 1); struct.pack_into("<i", c, 0xE4, 1); assert difference(s, read(bytes(c))) == "Willpower: 12500 -> 1\ncars 130: owned, unlocked -> unlocked", difference(s, read(bytes(c)))
    for bad, why in ((bytes(b[:-4]), "bytes"), (bytes(b[:0x1B00]) + b"\0" + bytes(b[0x1B01:]), "0x1b00"), (bytes(b[:0x4CF0]) + b"\2" + bytes(b[0x4CF1:]), "version 2")):
        try: read(bad); raise SystemExit("a damaged save was taken for a good one")
        except ValueError as e: assert why in str(e), e
    print("made-up save: OK")


def main(a):
    if a == ["--check"]: check(); return
    if a: files = [Path(p) for p in a[:2]]
    else: import game; files = sorted(game.SAVES.rglob("autosave.dat"), key=lambda p: p.stat().st_mtime)[-1:]
    if not files: raise ValueError("there is no save yet")
    s = [read(p.read_bytes()) for p in files]; print(difference(*s) if len(s) == 2 else f"{files[0]}\n{said(s[0], names())}")


if __name__ == "__main__":
    try: main(sys.argv[1:])
    except (ValueError, OSError) as e: sys.exit(f"Error: {e}")

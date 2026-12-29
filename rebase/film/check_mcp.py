"""Tests the MCP server of films: a drive, a film cut from it, mistakes in a film, pictures, a short recording with two styles and sound. Prints OK at the end."""
import json, re, subprocess, sys, tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent; sys.path.insert(0, str(HERE.parent / "common"))
from stdio_mcp import Client

with tempfile.TemporaryDirectory(prefix="dsf-film-") as folder, Client(HERE / "mcp_server.py", DSF_FILMS=folder) as c:
    def good(tool, **args): t, bad = c.tool(tool, **args); assert not bad, f"{tool}: {t}"; return t
    def wrong(what, tool, **args): t, bad = c.tool(tool, **args); assert bad and what in t, f"{tool} should have failed with {what!r}: {t}"
    assert "drives: none" in good("takes"); told = good("drive", name="try", seconds=8, wild=0.8, traffic=12, people=6); assert ": 8.0 s, up to" in told, told
    wrong("already", "drive", name="try"); wrong("letters", "drive", name="../try"); wrong("no film", "read_film", name="none")
    film = good("make_film", name="a", take="try", seconds=4, compare="original", split="sweep", more=["change 1 fade 1 hour=night weather=rain"]); assert "against look=original" in film and "change 1 fade 1" in film and "good: 4.00 s" in film, film
    short = "size 480x270\nfps 30\ntake try\nstyle look=modern2 quality=high dlss5=0\nagainst look=original\nsplit 0:1:18 1.5:0:18\nchange 0.8 fade 0.4 hour=night weather=rain\nshot from=1 to=2 speed=1 cam=side\nshot from=3 to=3.5 speed=0.5 cam=stand\n"
    assert "good: 2.00 s, 480x270" in good("write_film", name="a", words=short); before = good("read_film", name="a")
    for what, line in {"99": "shot from=1 to=99 cam=side", "nocam": "shot from=1 to=2 cam=nocam", "hour": "change 1 fade 1 hour=noon", "nothing": "nothing 1"}.items(): wrong(what, "write_film", name="a", words=short + line)
    assert good("read_film", name="a") == before, "a film with a mistake replaced a good one"
    assert "[picture" in good("look", name="a", at=[0.2, 1.4]); good("record", name="a"); wrong("being recorded", "record", name="a"); told = good("recording", wait=50); assert ": ready" in told, told
    told = good("drive", name="chase", after="try", car=271, gap=12); far = re.search(r"behind .*: (\d+) to (\d+) m away", told); assert far and int(far[1]) >= 4 and int(far[2]) < 60, told; wrong("no drive", "drive", name="b", after="none")
    assert "Challenger" in good("cast") and "Avoid_N" in good("cast", part="men"); x, z = map(float, re.search(r"at 5 s: x (-?\d+) y -?\d+ z (-?\d+)", good("takes", name="try")).groups())
    scene = f"size 480x270\nfps 30\ntake try\nstyle look=modern2 quality=high dlss5=0\nactor cop take=chase\nactor red car=171 at={x},{z},0\nactor ann person=3 at={x + 4},{z},0\ncue 1 cop siren on\ncue 1 red open left 0.5\ncue 1 ann walk {x + 4},{z + 5}\ncue 1 car open left 0.5\n"; shots = "shot from=2 to=3 cam=side on=cop\nshot from=2 to=3 cam=side on=red\nshot from=2 to=3 cam=side on=ann\n"
    assert "actor cop" in good("write_film", name="scene", words=scene + shots) and "[picture" in good("look", name="scene"); wrong("no actor", "write_film", name="scene", words=scene + "shot from=1 to=2 cam=side on=bob"); wrong("cannot", "write_film", name="scene", words=scene + "cue 1 ann horn\n" + shots)
    assert "chase:" in good("examples") and "take mine-lead" in good("examples", which="chase", name="mine"); wrong("no example", "examples", which="none")
    whole = f"size 480x270\nfps 30\ntake own\nstyle look=modern2 quality=high dlss5=0\ndrive own at=-4265,1248,103 seconds=3 wild=0.2 traffic=6 people=0\nactor ann person=3 by=2,-9,3,90\ncue 1 ann walk -9,8\nshot from=1 to=2.5 cam=side on=ann\n"
    assert "drive own: not there yet" in good("write_film", name="whole", words=whole) and not (Path(folder) / "takes/own.take").exists(); assert "[picture" in good("look", name="whole") and "own" in good("takes")
    assert "not there yet" not in good("read_film", name="whole"); wrong("made in another way", "write_film", name="whole", words=whole.replace("seconds=3", "seconds=4")); wrong("has to stand above", "write_film", name="whole", words="drive b after=c\n" + whole + "drive c\n")
    movie = next(Path(folder).glob("a-*.mp4")); probe = json.loads(subprocess.run(["ffprobe", "-v", "error", "-show_streams", "-of", "json", movie], capture_output=True, text=True, check=True).stdout)["streams"]
    video, sound = (next(s for s in probe if s["codec_type"] == t) for t in ("video", "audio")); assert (video["width"], video["height"], video["nb_frames"]) == (480, 270, "60"), video; assert abs(float(sound["duration"]) - 2) < 0.1, sound
    left = [p.name for p in Path(folder).iterdir() if "part" in p.name or p.suffix in (".log", ".new")]; assert not left, left; good("record", name="a"); assert good("stop_recording") == "stopped: 1"
print("OK")

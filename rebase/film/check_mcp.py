"""Tests the MCP server of films: a drive, a film cut from it, mistakes in a film, pictures, a short recording with two styles and sound. Prints OK at the end."""
import json, subprocess, sys, tempfile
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
    movie = next(Path(folder).glob("a-*.mp4")); probe = json.loads(subprocess.run(["ffprobe", "-v", "error", "-show_streams", "-of", "json", movie], capture_output=True, text=True, check=True).stdout)["streams"]
    video, sound = (next(s for s in probe if s["codec_type"] == t) for t in ("video", "audio")); assert (video["width"], video["height"], video["nb_frames"]) == (480, 270, "60"), video; assert abs(float(sound["duration"]) - 2) < 0.1, sound
    left = [p.name for p in Path(folder).iterdir() if "part" in p.name or p.suffix in (".log", ".new")]; assert not left, left; good("record", name="a"); assert good("stop_recording") == "stopped: 1"
print("OK")

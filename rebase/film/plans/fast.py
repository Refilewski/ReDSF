"""The fast film: 67 s, 74 cuts, each on a beat of DJ Shadow, "100 Metre Dash" (the last 39 bars: only drums, 16 beats of quiet, then everything, and its own end). Made on 2026-12-27 as ReDSF-fast.mp4. Run by showcase.py, which says what the words mean."""
NAME, SONG, BPM = "v2", "100 Metre Dash", 139.525; BEAT = 60 / BPM; START = .358 + 226 * BEAT
WARM, PLAIN, COOL = grade([1.05, 1, .95], [1.03, 1.03, 1.05], 1.08), grade([1.04, 1.03, 1.02], [1.05] * 3, 1.08), grade([.99, 1.02, 1.08], [1.04, 1.03, 1], 1)
DARK, WET, GLOOM = grade([1.2, 1.17, 1.14], [.86, .86, .87], 1.04), grade([1.12, 1.1, 1.08], [.92] * 3, 1.05), grade([1.05, 1.08, 1.13], [.9, .9, .88], 1.02)
END = ("sf-19-end.mp4", .1, WARM)

shot("dusk", 4, "v2-p7", 1.95, "stand", "hour=sunset", WARM); shot("round", 2, "v2-g25", 9.35, "stand", "hour=day", PLAIN); shot("waves", 2, "sf-bridge", 10, "free", "hour=day weather=storm", GLOOM, keys=("-2700 1.8 -1250 -0.12 -0.02 40", "-2697 5 -1150 -0.15 -0.03 40"))
shot("wet", 8, "v2-g34", 1.7, "stand", "hour=night weather=rain", WET, pace=(.8,)); shot("street", 2, "v2-g20", 3.4, "quarter", "hour=day", PLAIN); shot("lamps", 2, "v2-g28", 2.1, "stand", "hour=night", DARK)
shot("snow", 4, "v2-p6", 14.2, "quarter", "hour=afternoon weather=snow", COOL); shot("roofs", 4, "sf-bridge", 10, "free", "hour=golden", WARM, keys=("-1000 150 1250 0.62 -0.2 50", "-930 128 1340 0.7 -0.17 50"))
shot("gallardo", 2, "sf-motorway", 5, "side", "hour=sunset", WARM); shot("tyre", 1, "v2-g17", 7.5, "wheel", "hour=golden", WARM); shot("above", 1, "v2-g25", 9.4, "top", "hour=day", PLAIN)
shot("sea", 8, "sf-bridge", 10, "free", "hour=golden", WARM, keys=("-2700 2.2 -1190 0.02 -0.06 44", "-2712 7 -1120 -0.12 -0.03 40")); shot("smoke", 8, "v2-g38", 10.25, "orbit angle=20,75 high=0.4,0.8", "hour=golden", WARM, pace=(.6, .3, .35))
shot("drift", 4, "v2-g17", 7.05, "stand", "hour=day", PLAIN)
CARS = {171: 1, 189: 1, 215: 1, 232: 1, 132: .5, 248: .5, 241: .5, 224: .5, 217: .5, 205: .5, 259: .5, 210: .5}
for car, beats in CARS.items(): shot(f"car{car}", beats, f"v2-car{car}", 5 if car == 210 else 8, "front angle=28,24 far=5.6 high=0.55 fov=34", "hour=golden", WARM)
for hour, look in (("day", PLAIN), ("golden", WARM), ("sunset", WARM), ("night", DARK)): shot(f"at-{hour}", 2, "v2-p5", 8 + ["day", "golden", "sunset", "night"].index(hour) * 2 * BEAT, "quarter", f"hour={hour}", look)
shot("rain", 3, "sf-calm2", 5.5, "wheel", "hour=night weather=rain", WET); shot("storm", 3, "v2-p7", 2.0, "stand", "hour=afternoon weather=storm", GLOOM)
shot("clouds", 4, "sf-bridge", 10, "free", "hour=day", PLAIN, keys=("-1500 95 -300 0.35 -0.10 52", "-1450 110 -200 0.3 -0.12 52")); shot("ocean", 4, "sf-bridge", 10, "free", "hour=sunset", WARM, keys=("-2722 1.4 -1270 0.06 -0.04 40", "-2724 2.6 -1150 0.02 -0.04 40"))
shot("paint", 4, "v2-p8", 13.6, "nose", "hour=golden", WARM); shot("bus", 3, "trial1", 17.95, "drone", "hour=day", PLAIN); shot("beetle", 3, "v2-p2", 21.95, "front", "hour=afternoon", PLAIN, pace=(1, .5, .5)); shot("near", 4, "v2-p1", 6, "drone", "hour=afternoon", PLAIN)
shot("race", 8, "v2-p6", 10, "bumper", "hour=afternoon", PLAIN, pace=(1.4,))
shot("mill", 8, "v2-p6", 10, "chase", "hour=day", {}, film="lines"); shot("bend", 8, "v2-p3", 4.9, "stand", "hour=sunset", {}, pace=(.8,), film="lines"); shot("cross", 4, "v2-g20", 3.1, "quarter", "hour=day", {}, film="lines")
shot("face", 4, "sf-bridge", 26, "front angle=20,-8 far=4.4,3.7 high=0.75,0.7 fov=26 aim=0.35,0", "hour=golden", WARM)
# the game itself has only the day: a comparison with it at night or in rain would not be fair
for name, beats, *rest, pace in (("turn", 8, "v2-g25", 8.45, "stand", .75), ("skyline", 2, "sf-bridge", 10, "free", 1), ("side", 2, "v2-p5", 9, "side", 1), ("corner", 2, "v2-p8", 13.5, "stand", 1), ("bay", 2, "sf-bridge", 10, "free", 1), ("slide", 2, "v2-g38", 3.7, "stand", 1)):
    shot(name, beats, *rest, "hour=day", PLAIN, pace=(pace,), old=True, keys=dict(skyline=("-1500 95 -300 0.35 -0.10 52", "-1475 102 -250 0.33 -0.11 52"), bay=("-2700 2.2 -1190 0.02 -0.06 44", "-2706 4.5 -1155 -0.05 -0.05 42")).get(name, ()))
# the lines between two styles: beat of the shot, how much belongs to the left one, tilt. They jump on the beats. Never past 90 degrees: the names of the styles stay in their corners
LINES |= {"mill": [(0, 1, 18), (1.7, 1, 18), (2, .5, 18), (3.7, .5, 18), (4, .24, 18), (4.7, .24, 18), (5, .76, 18), (6.7, .76, 18), (7.2, 0, 18)], "bend": [(0, .5, 18), (1.6, .5, 18), (2.2, .5, -18), (3.6, .5, -18), (4.2, .5, 90), (5.6, .5, 90), (6.2, .5, 18), (7.0, .5, 18), (7.4, 0, 18)],
         "cross": [(0, 1, 18), (.7, 1, 18), (1, .5, 18), (1.8, .5, 18), (2.1, .2, 18), (2.8, .2, 18), (3.2, 0, 18)]}

# ---- the edit
cut("dusk", 4, flash=1); cut("round", 2); cut("waves", 2); cut("wet", 2, 3); cut("street", 2); cut("lamps", 2); cut("snow", 2); cut("roofs", 2); cut("gallardo", 2)
for name in ("tyre", "above", "paint", "car248"): cut(name, 1 if name != "car248" else .5, flash=.5)
cut("car259", .5, flash=.5)
cut("sea", 8, hit=0, caption=("logo", 8)); cut("smoke", 8, hit=0, caption=("engine", 7.5), fade_out=.4)
cut("drift", 4, flash=1, tremble=1, caption=("rust", 4)); cut("roofs", 4, caption=("city", 4))
for i, (car, beats) in enumerate(CARS.items()): cut(f"car{car}", beats, flash=.35, **({"caption": ("cars", 8)} if i == 0 else {}))
cut("mill", 8, flash=.6)
for hour in ("day", "golden", "sunset", "night"): cut(f"at-{hour}", 2, caption=(hour, 2))
for i in range(8): cut("turn-old" if i % 2 == 0 else "turn", 1, i, hit=.05, flash=.4, caption=("original" if i % 2 == 0 else "modern", 1))
cut("rain", 3, caption=("rain", 3)); cut("storm", 3, flash=1, caption=("storm", 3)); cut("snow", 2, 2, caption=("snow", 2)); cut("clouds", 4, caption=("clouds", 4)); cut("ocean", 4, caption=("water", 4)); cut("paint", 4, caption=("rays", 4)); cut("face", 4, caption=("dlss", 4)); cut("cross", 4, flash=.6); cut("bend", 8, flash=.6)
cut("bus", 3, caption=("damage", 6)); cut("beetle", 3, tremble=1); cut("near", 4, caption=("traffic", 4))
for i, name in enumerate(("fsr", "frames", "hdr", "textures", "camera", "replays", "songs", "physics")): cut("race", 1, i, hit=.05, flash=.25, caption=(name, 1))
for name in ("skyline", "side", "corner", "bay", "slide"): cut(name + "-old", 1, flash=.5, caption=("original", 1)); cut(name, 1, 1, flash=.5, caption=("modern", 1))
cut("end", 12, flash=1, caption=("end", 11), fade_out=1.8)

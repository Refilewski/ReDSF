"""The film about the weather: night, rain, storm and snow in the Original look, and beside them the same in Modern. 61 s of Big Joe Louis and the Soul Investigators, "Go-Go Train" (the user's choice, 2026-12-27), its last part: 18 beats of little, then everything, and its own end.
The game itself has only the day: everything else in the Original look is ours, which the pictures over the film say ("in Original"). Run by showcase.py, which says what the words mean."""
NAME, SONG, START, BEAT, LATE = "w", "Go-Go Train", 103.689, .5345, .35
# people play it, so its beats are not even: found by a tracker (jumps of loudness in three bands, dynamic programming around 112 a minute), seconds from START
BEATS = [0.000, 0.534, 1.080, 1.608, 2.154, 2.688, 3.239, 3.779, 4.325, 4.859, 5.416, 5.939, 6.490, 7.024, 7.564, 8.086, 8.638, 9.178, 9.729, 10.257, 10.815, 11.360, 11.894, 12.452, 13.021, 13.555, 14.118, 14.658, 15.226, 15.772, 16.318, 16.840, 17.380, 17.937, 18.500, 19.046, 19.598, 20.143, 20.683, 21.229,
         21.780, 22.314, 22.866, 23.388, 23.951, 24.503, 25.037, 25.571, 26.122, 26.657, 27.214, 27.754, 28.305, 28.845, 29.391, 29.919, 30.465, 31.010, 31.544, 32.078, 32.636, 33.170, 33.692, 34.238, 34.778, 35.312, 35.840, 36.374, 36.908, 37.436, 37.970, 38.499, 39.039, 39.555, 40.095, 40.612, 41.140, 41.639, 42.173, 42.696,
         43.230, 43.758, 44.292, 44.826, 45.343, 45.912, 46.434, 46.945, 47.491, 48.013, 48.547, 49.070, 49.609, 50.126, 50.672, 51.194, 51.722, 52.245, 52.779, 53.301, 53.830, 54.375, 54.892, 55.409, 55.948, 56.471, 57.028, 57.527, 58.091, 58.613, 59.147, 59.675]
CITY = ("-1000 150 1250 0.62 -0.2 50", "-930 128 1340 0.7 -0.17 50")


def flash(beat): return 2 - beat * BEAT  # the first lightning on this beat of the shot
def only(name, beats, take, at, cam, mood, **more): shot(name, beats, take, at, cam, mood, {}, old="only", **more)


# one drive through every weather
for i, (name, beats, mood) in enumerate((("day", 4, "hour=day"), ("night", 2, "hour=night"), ("rain", 2, "hour=day weather=rain"), ("storm", 2, "hour=day weather=storm"), ("snow", 2, "hour=day weather=snow"))): only(f"through-{name}", beats, "v2-p5", 8 + (4 + 2 * (i - 1) if i else 0) * BEAT, "quarter", mood, early=flash(0) if name == "storm" else None)
only("city", 6, "sf-bridge", 10, "free", "hour=night weather=storm", keys=CITY, early=flash(2))
only("night1", 4, "v2-g28", 2.1, "stand", "hour=night"); only("night2", 2, "v2-p6", 14.2, "quarter", "hour=night"); only("night3", 2, "v2-p7", 1.95, "stand", "hour=night"); only("night4", 4, "v2-p8", 13.6, "quarter", "hour=night"); only("night5", 4, "v2-p1", 6, "drone", "hour=night", film="extra")  # night4 came out nearly black and is not in the edit
only("rain1", 4, "v2-g34", 1.7, "stand", "hour=night weather=rain", pace=(.8,)); only("rain2", 2, "v2-g20", 3.4, "quarter", "hour=day weather=rain"); only("rain3", 2, "sf-calm2", 5.5, "wheel", "hour=night weather=rain"); only("rain4", 4, "v2-p3", 4.9, "stand", "hour=day weather=rain", pace=(.8,))
only("storm1", 4, "v2-p7", 2.05, "stand", "hour=day weather=storm", early=flash(0)); only("snow3", 2, "v2-g17", 7.05, "stand", "hour=day weather=snow"); only("storm2", 2, "v2-g17", 7.5, "wheel", "hour=day weather=storm"); only("snow2", 2, "v2-p8", 13.5, "stand", "hour=day weather=snow")
only("storm3", 2, "v2-g25", 9.35, "stand", "hour=night weather=storm", early=flash(0)); only("snow1", 4, "v2-p1", 6, "drone", "hour=day weather=snow"); only("storm4", 4, "v2-p6", 10, "bumper", "hour=night weather=storm", early=flash(2)); only("snow4", 4, "v2-g28", 2.1, "quarter", "hour=night weather=snow")
# with a line between the two looks
for name, take, at, cam, mood, early in (("night", "v2-p6", 10, "chase", "hour=night", None), ("rain", "v2-g20", 3.1, "quarter", "hour=night weather=rain", None), ("storm", "v2-g38", 3.7, "stand", "hour=day weather=storm", flash(1)), ("snow", "v2-p3", 4.9, "stand", "hour=day weather=snow", None)): shot(f"line-{name}", 4, take, at, cam, mood, {}, film="lines", early=early)
LINES |= {"line-night": [(0, 1, 18), (.7, 1, 18), (1, .5, 18), (1.7, .5, 18), (2, .24, 18), (2.7, .24, 18), (3, .5, 18), (3.8, .5, 18)], "line-rain": [(0, .5, 18), (.8, .5, 18), (1, .5, -18), (1.8, .5, -18), (2, .76, 18), (2.8, .76, 18), (3, .3, 18), (3.8, .3, 18)],
          "line-storm": [(0, .5, 18), (1.8, .5, 18), (2.2, .5, 90), (3.8, .5, 90)], "line-snow": [(0, .76, 18), (.8, .76, 18), (1, .24, 18), (1.8, .24, 18), (2, .5, -18), (2.8, .5, -18), (3, .5, 18), (3.8, .5, 18)]}
# the same moment, one beat this, one beat that
for name, take, at, cam, mood in (("night", "v2-g25", 8.45, "stand", "hour=night"), ("rain", "v2-p7", 1.95, "quarter", "hour=day weather=rain"), ("storm", "v2-p5", 9, "side", "hour=afternoon weather=storm"), ("snow", "v2-p6", 14.2, "quarter", "hour=afternoon weather=snow")): shot(f"both-{name}", 4, take, at, cam, mood, {}, old=True)

# ---- the wild edit (the user, 2026-12-27: "some insane editing"; the calm one is ReDSF-weather-3.mp4). Drives m-*: wild 1 with much traffic; seconds of the crashes from --takes
def mad(name, beats, take, at, cam, mood, **more): only(name, beats, take, at, cam, mood, film=more.pop("film", "nice1"), **more)


mad("busnight", 2, "p-15", 14.4, "chase", "hour=night"); mad("busrain", 4, "r-08", 9.9, "stand", "hour=day weather=rain", pace=(1, .3, .3)); mad("cobrabus", 2, "p-08", 11.2, "stand", "hour=day weather=snow")
mad("cobra", 2, "r-08", 2.7, "stand", "hour=day weather=snow"); mad("cobraface", 2, "p-08", 2.8, "front", "hour=night weather=rain"); mad("zonda", 2, "p-07", 2.0, "stand", "hour=night"); mad("zondanose", 2, "p-07", 2.5, "nose", "hour=day weather=storm", early=flash(0)); mad("zondarain", 3, "m-22", 2.4, "stand", "hour=day weather=rain")
mad("traffic", 4, "m-12", 5.5, "bumper", "hour=night weather=rain", pace=(1.5,)); mad("above", 4, "m-01", 2.2, "top", "hour=night"); mad("slope", 2, "m-03", 6.8, "stand", "hour=day weather=storm", early=flash(0)); mad("countach", 2, "r-06", 3.2, "stand", "hour=night weather=rain")
mad("stormhit", 2, "q-14", 6.0, "stand", "hour=day weather=storm", early=.2); mad("snowhit", 2, "p-14", 6.4, "stand", "hour=day weather=snow"); mad("nighthit", 2, "r-01", 3.3, "stand", "hour=night"); mad("snowabove", 4, "m-01", 2.2, "top", "hour=day weather=snow")
# time stands still and the camera goes round the crash
mad("stop", 4, "r-08", 10.7, "orbit angle=150,330 far=6.6 high=0.9 fov=40", "hour=day weather=snow", pace=(.06,), film="freeze2"); mad("stop2", 4, "p-15", 14.8, "orbit angle=108,18 far=6.8 high=0.8 fov=40", "hour=day", pace=(.06,), film="freeze2")
# one drift, once round the car, and every half beat it is another world: day, night, rain, storm, snow, Original and Modern by turns
WORLDS = ["hour=day", "hour=night", "hour=day weather=rain", "hour=day weather=storm", "hour=day weather=snow", "hour=night weather=rain", "hour=night weather=snow", "hour=golden"]; HALF, PACE, TURN = .5 * BEAT, .5, 400 / (8 * BEAT)
for i in range(16):
    a, late = i * HALF, .5 * BEAT + LATE; one = (f"turn{i}", .5, "v2-g25", 8.45 + a * PACE, f"orbit angle={110 + (a - .1) * TURN:.2f},{110 + (a + late) * TURN:.2f} far=6.2 high=0.7 fov=40", WORLDS[i // 2])
    shot(*one, {}, pace=(PACE,), early=.1, film="turn", old="only" if i % 2 == 0 else False)

# ---- the cuts
A, B = dict(spin=26, hit=0), dict(whip=1, hit=0); C, D = dict(spin=-26, hit=0), dict(whip=-1, hit=0); BANG = dict(tremble=1, split=1.4, volume=-7)
cut("stop2", 4, hit=0, split=1.5, volume=-9)
for name in ("night", "rain", "storm", "snow"): cut(f"through-{name}", 1, split=1, caption=(name, 1))
cut("city", 6, hit=0, caption=("logo", 5.5), leave=1)
cut("traffic", 2, whip=1, hit=0, pump=(1, 1.5)); [cut("traffic", .25, 2, hit=.06 + .03 * i) for i in range(4)]; [cut("nighthit", .25, 0, hit=.1, **({"negative": .034} if i == 3 else {})) for i in range(4)]
for name, (one, two, three, hit, last) in {"night": ("night1", "zonda", "above", "busnight", "night3"), "rain": ("zondarain", "cobraface", "rain1", "countach", "rain3"), "storm": ("storm1", "zondanose", "slope", "stormhit", "storm2"), "snow": ("cobra", "snow1", "snow3", "cobrabus", "snowabove")}.items():
    white = .2 if name == "snow" else 1
    cut(one, 2, flash=white, tremble=.6, pump=(1,), caption=(f"now-{name}", 2)); cut(two, 1, **A); cut(three, .5, split=1); cut(three, .5, 1 if name != "snow" else .5, hit=.1)
    cut(hit, 1, .5 if name in ("night", "storm") else 0, **BANG); cut(hit, .5, 1, back=True, hit=0, negative=.034); cut(hit, .5, 1, hit=.12, volume=-7); cut(last, 1, **B); cut(two, .5, .5, **D); cut(one, .25, .5, split=1); cut(three, .25, .25)
for i in range(16): cut(f"turn{i}", .5, hit=.05, **({"caption": ("anylook", 4)} if i == 0 else {"caption": ("anyweather", 4)} if i == 8 else {}))
for i, name in enumerate(("night", "rain", "storm", "snow")): cut(f"line-{name}", 2, **(A, B, C, D)[i]); [cut(f"both-{name}" + ("-old" if j % 2 == 0 else ""), .5, j * .5 + .5, hit=.07, caption=("original" if j % 2 == 0 else "modern", .5)) for j in range(4)]
cut("stop", 4, flash=1, hit=0, split=1.5, volume=-9)
fast = [("night2", 0), ("cobra", .5), ("zondarain", .5), ("storm3", 0), ("above", 1), ("both-snow", 0), ("rain2", 0), ("nighthit", .5), ("snow3", .5), ("zondanose", 0), ("both-rain", 1), ("night5", 1), ("slope", .5), ("cobraface", 0), ("snowhit", .5), ("storm4", 1), ("both-night", 1), ("countach", .5), ("through-day", 1), ("snow4", 0)]
for i in range(24): name, at = fast[(i * 3) % 20]; cut(name, .5, at, **(A, dict(split=1), B, dict(hit=.12), C, dict(split=1), D, dict(hit=.12))[i % 8])
cut("traffic", 2, 1.5, **B, pump=(.5, 1, 1.5))
for i in range(24): name, at = fast[(i * 7) % 20]; cut(name, .25, at + .25, hit=.06, **({"split": 1.5} if i % 4 == 1 else {}))
cut("busrain", 4, tremble=1, split=2, negative=.034, volume=-6)
cut("end", 12, flash=1, caption=("end", 11), fade_out=1.8)

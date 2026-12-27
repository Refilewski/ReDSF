"""The calm showcase (the user, 2026-12-27: no fast changes, slow comparisons, nothing played backwards, other music): every weather first in Original, then one line that goes slowly over the picture until all of it is Modern. The end of Sugarman 3, "Funky So And So", with its own end.
The drives were made by the program's own driver (engine/src/pilot.rs) and touch nothing. Run by showcase.py, which says what the words mean."""
NAME, SONG, START, BEAT, LATE = "c", "Funky So And So", 132.377, .576, .35
BEATS = [0.000, 0.575, 1.173, 1.753, 2.345, 2.943, 3.500, 4.081, 4.650, 5.253, 5.793, 6.356, 6.949, 7.512, 8.075, 8.655, 9.178, 9.712, 10.281, 10.849, 11.378, 11.941, 12.486, 13.044, 13.613, 14.176, 14.756, 15.314, 15.894, 16.463, 17.014, 17.601, 18.187, 18.767, 19.331, 19.917, 20.515, 21.072, 21.624, 22.210, 22.802, 23.388, 23.969, 24.572, 25.182, 25.774, 26.349, 26.900, 27.475, 28.044, 28.619, 29.193, 29.762, 30.343, 30.917, 31.480, 32.038, 32.607, 33.187, 33.762, 34.336, 34.894, 35.463, 36.032, 36.577, 37.146, 37.709, 38.278, 38.859, 39.433, 40.014, 40.577, 41.140, 41.703, 42.272, 42.835, 43.410, 43.984, 44.565, 45.122, 45.697, 46.260, 46.835, 47.403, 48.001, 48.576, 49.162, 49.714, 50.294, 50.863, 51.438, 51.984, 52.547, 53.133, 53.684, 54.236, 54.782, 55.310, 55.873, 56.436, 57.028, 57.585, 58.154, 58.706, 59.257, 59.826, 60.383, 60.941, 61.539, 62.113, 62.676, 63.222, 63.756, 64.331, 64.900, 65.457, 66.020, 66.601, 67.152, 67.715, 68.278, 68.853, 69.410, 69.973, 70.554, 71.140, 71.715, 72.278, 72.835, 73.421, 73.996, 74.548, 75.116, 75.674, 76.254, 76.829, 77.427, 77.990, 78.565, 79.139, 79.726, 80.306, 80.887, 81.461, 82.042, 82.611, 83.162, 83.743, 84.329, 84.898, 85.461, 86.047, 86.610, 87.173, 87.742, 88.305, 88.880, 89.461, 90.030, 90.569, 91.127, 91.696, 92.282, 92.868, 93.443, 94.023, 94.586, 95.167]
CITY = ("-1000 150 1250 0.62 -0.2 50", "-930 128 1340 0.7 -0.17 50")
CLEAR = grade([1.14] * 3, [.93] * 3, 1.06)  # Original is dark in rain and at night; never on a comparison

FPS = 120  # two pictures for each one of the film, for the blended frames
# sharper, a glow around what is bright, more contrast and colour, darker corners: little of each, and as bright on the whole as before (measured on six pictures). Not `eq` for the colour: it cuts fractions off and greys turn green
FINISH = ("unsharp=5:5:.45:3:3:0,format=gbrp,split[a][b];[b]scale=iw/4:ih/4,curves=all='0/0 .62/0 .85/.55 1/1',gblur=sigma=14,scale=2560:1080:flags=bilinear[g];[a][g]blend=all_mode=screen:all_opacity=.4,"
          "curves=all='0/0 .1/.108 .3/.32 .6/.645 .85/.89 1/1',colorchannelmixer=1.0787:-.0715:-.0072:0:-.0213:1.0285:-.0072:0:-.0213:-.0715:1.0928,vignette=PI/12")


def flash(beat): return 2 - beat * BEAT  # the first lightning on this beat of the shot
def only(name, beats, take, at, cam, mood, **more): shot(name, beats, take, at, cam, mood, CLEAR, old="only", **more)


shot("city", 8, "sf-bridge", 10, "free", "hour=afternoon", {}, keys=CITY)
only("night", 8, "q-09", 10.9, "quarter", "hour=night"); only("rain", 8, "r-08", 8.8, "quarter", "hour=day weather=rain"); only("storm", 8, "q-06", 1.7, "stand", "hour=day weather=storm", early=flash(1)); only("snow", 8, "p-07", 1, "stand", "hour=day weather=snow")
for name, take, at, cam, mood, early in (("day", "r-06", 1.2, "quarter", "hour=day", None), ("night", "p-15", 12.2, "chase", "hour=night", None), ("rain", "r-01", 1, "side", "hour=day weather=rain", None), ("storm", "q-14", 4.2, "quarter", "hour=day weather=storm", flash(2)), ("snow", "p-08", 5.5, "quarter", "hour=day weather=snow", None)):
    shot(f"line-{name}", 12, take, at, cam, mood, {}, film=f"lines-{name}", early=early); LINES[f"line-{name}"] = [(0, 1, 18), (1.5, 1, 18), (4, .72, 18), (6, .5, 18), (8, .28, 18), (10.5, 0, 18), (12, 0, 18)]
shot("best", 8, "r-08", 8.8, "front", "hour=day", {}); shot("slow", 8, "p-15", 14.7, "orbit angle=120,20 far=6.8 high=0.9 fov=40", "hour=afternoon", {}, pace=(.2,))
shot("slower", 10, "p-15", 14.6, "orbit angle=130,10 far=6.8 high=0.9 fov=40", "hour=afternoon", {}, pace=(.2,), film="slow")  # "slow" is in the recording, not in the edit
for name, take, at, cam, mood in (("gt", "p-14", 5.4, "quarter", "golden"), ("ruf", "p-19", 5.4, "side", "day"), ("countach", "p-05", 8, "wheel", "afternoon"), ("zonda", "q-10", 5, "front", "golden")): shot(name, 8, take, at, cam, f"hour={mood}", {}, film="more")  # other cars, other hours

# ---- the edit
cut("city", 8, hit=0, caption=("logo", 7)); cut("line-day", 12, hit=0, caption=("original", 3))
for name in ("night", "rain", "storm", "snow"): cut(name, 8, hit=0, caption=(name, 5)); cut(f"line-{name}", 12, hit=0, caption=("original", 3))
cut("gt", 8, hit=0, caption=("modern", 5)); cut("ruf", 8, hit=0); cut("countach", 8, hit=0); cut("zonda", 8, hit=0)
cut("best", 8, hit=0); cut("slower", 10, hit=0); cut("end", 10, hit=0, caption=("end", 9), fade_out=1.5)

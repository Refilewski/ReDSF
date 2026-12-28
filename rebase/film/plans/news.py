"""The new things of 0.1.2 (the user, 2026-12-28: Shift, boost, hitting things, a jump from a ramp, the interface): scenes played by the program with instruments and sounds (`play`), and three of the same drives seen from outside.
Hits are wanted here; the rest as the user likes it: one thing at a time, 4 to 8 s each, nothing backwards. Big Joe Louis, "Go-Go Train" (the user's choice), from its beginning. A beat is about 0.54 s."""
NAME, SONG, START, BEAT, LATE, LEVEL, CLIPS_AT = "n", "Go-Go Train", 0.546, .539, .3, -5, -7
BEATS = [0.000, 0.540, 1.068, 1.608, 2.159, 2.705, 3.256, 3.761, 4.301, 4.835, 5.369, 5.909, 6.432, 6.977, 7.523, 8.080, 8.632, 9.160, 9.717, 10.257, 10.820, 11.383, 11.912, 12.446, 12.980, 13.519, 14.065, 14.599, 15.139, 15.667, 16.219, 16.741, 17.287, 17.833, 18.378, 18.901, 19.446, 19.980, 20.497, 21.060, 21.600, 22.134, 22.686, 23.220, 23.759, 24.282, 24.816, 25.356, 25.913, 26.436, 26.981, 27.521, 28.055, 28.589, 29.123, 29.681, 30.220, 30.743, 31.306, 31.846, 32.392, 32.914, 33.454, 34.005, 34.522, 35.097, 35.636, 36.165, 36.716, 37.244, 37.767, 38.318, 38.858, 39.416, 39.938, 40.495, 41.053, 41.592, 42.126, 42.661, 43.212, 43.746, 44.280, 44.820, 45.354, 45.917, 46.434, 46.968, 47.502, 48.024, 48.582, 49.104, 49.644, 50.172, 50.706, 51.217, 51.745, 52.279, 52.813, 53.348, 53.905, 54.433, 54.996, 55.524, 56.087, 56.627, 57.173, 57.707, 58.253, 58.787, 59.315, 59.867, 60.401, 60.946, 61.480, 62.014, 62.560, 63.094, 63.634, 64.191, 64.760, 65.259, 65.811, 66.345, 66.885, 67.419, 67.953, 68.493, 69.038, 69.572, 70.118, 70.646, 71.186, 71.709, 72.220, 72.794, 73.334, 73.874, 74.408, 74.936, 75.476, 76.010, 76.550, 77.061, 77.618]

HEAD = "size 2560x1080\nfps 60\nstyle look=modern2 quality=best hour="
play("boost", HEAD + "golden\nat -3011,-1122,170\ntraffic 14\npeople 0\nlong 8\nkeep n-boost\n0 speed 27\n0 gas 1\n1.5 boost 1\n4 boost 0", .6)
play("ram", HEAD + "day\ntraffic 50\npeople 30\nlong 6\nkeep n-ram\n0 behind 21 15\n0 aim 1\n0 gas 0.5\n0.6 ram 1\n2.1 ram 0\n2.1 gas 1", .1)
play("props", HEAD + "day\ntraffic 50\npeople 30\nlong 7\n0 behind 40 18\n0 gas 0.6\n1 ram 1\n2.6 ram 0", 2.4)
play("hydrant", HEAD + "day\ntraffic 16\npeople 30\nlong 7\n0 prop 14 9 0 1 hydrant\n0 gas 0.2\n1.35 gas 0\n1.35 brake 1\n1.35 hand 1\n2.2 brake 0", .3)
play("jump", HEAD + "afternoon\nat -4151,1276,83\ntraffic 50\npeople 20\nlong 5\nkeep n-jump\n0 behind 24 28 truck\n0 gas 1\n0 aim 1\n0.2 boost 1", 0)
play("shift", HEAD + "golden\ntraffic 40\npeople 40\nlong 10\n0 pilot 0.2\n0 speed 14\n1.5 shift\n3 seek 1\n5.6 shift\n5.7 seek 0", .3)
play("heights", HEAD + "night\ntraffic 45\npeople 30\nlong 11\n0 pilot 0.2\n0 speed 14\n0.3 shift\n2 climb 1\n4 climb 1\n6 climb 1", 2.05)
play("police", HEAD + "afternoon\ntraffic 24\npeople 20\npolice 1\nlong 9\nkeep n-police\n0 speed 20\n0 pilot 0.7\n0.5 police 3", 1.6)
play("menu", HEAD + "day\ntraffic 30\npeople 30\nlong 12\n0 pilot 0.2\n0 speed 14\n0.8 map 1\n3.4 map 0\n4.2 menu main\n5.4 key 150\n5.8 key 150\n6.2 key 150\n7.2 menu cars", .4)

shot("side", 8, "n-boost", .2, "side", "hour=golden", {}); shot("fly", 10, "n-jump", 1.15, "stand", "hour=afternoon", {}, pace=(.45,)); shot("chased", 8, "n-police", 2., "front", "hour=afternoon", {})

cut("side", 8, hit=0, caption=("logo", 7)); cut("boost", 10, hit=0, caption=("boost", 5)); cut("ram", 6, hit=0, caption=("ram", 4)); cut("props", 8, hit=0, caption=("props", 5)); cut("hydrant", 8, hit=0, caption=("hydrant", 5))
cut("jump", 6, hit=0, caption=("jump", 5)); cut("fly", 10, hit=0); cut("shift", 16, hit=0, caption=("shift", 7)); cut("heights", 14, hit=0, caption=("heights", 7)); cut("police", 8, hit=0, caption=("police", 5)); cut("chased", 8, hit=0)
cut("menu", 20, hit=0, caption=("map", 5)); cut("end", 10, hit=0, caption=("end", 9), fade_out=1.5)

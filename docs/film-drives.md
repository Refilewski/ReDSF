# The best drives for films

Made by `python rebase/film/drives.py` from the 144 drives in `engine/films/takes`, which lie only on this disk; do not edit by hand. How to use them: `film.md`.

- **Clean**: the longest piece in seconds in which the car touches nothing. **Drift**: up to three longest slides in that piece. **From, to**: x and z of the city, for `at x,z,heading` in a `.play`.
- First the places somebody looked at (they have words), then what the films already used, then by seconds of drift. The program chose the rest by numbers alone: look at a picture before using it (`--still`).

| Drive | Place | Car | Clean, s | Top km/h | Drift, s | From, to (x, z) | Used in plans |
|---|---|---|---|---|---|---|---|
| `sf-bridge` | Golden Gate; best for Original beside Modern | Dodge Challenger R/T (Tanner) | 0-45 | 68 | 2.9-3.5 | -3045, -979 to -2917, -1647 | calm, fast, redsf013, tiktok_full, weather |
| `n-jump` | jump off the ramp truck | Dodge Challenger R/T (Tanner) | 0-4 (hits outside it) | 115 | 2.9-4.0 | -4056, 1283 to -4056, 1283 | news, redsf013, tiktok_full |
| `n-boost` | boost on the Golden Gate | Dodge Challenger R/T (Tanner) | 0-8 | 183 | - | -3011, -1122 to -2979, -1302 | news, redsf013, tiktok_full |
| `sf-hills` | green hills and houses, warm sun | Dodge Challenger R/T (Tanner) | 0-35 (hits outside it) | 96 | 2.0-3.0, 3.8-4.8, 20.1-20.8 | -4265, 1248 to -3815, 1140 | redsf013, tiktok_full |
| `n-police` | police chase | Dodge Challenger R/T (Tanner) | 4-5 (hits outside it) | 101 | - | -208, 1891 to -208, 1891 | news, tiktok_full |
| `n-ram` | ram, hits a car on purpose | Dodge Challenger R/T (Tanner) | 0-1 (hits outside it) | 161 | - | -324, 1939 to -324, 1939 | redsf013, tiktok_full |
| `sf-downtown` | tall buildings of downtown | Dodge Challenger R/T (Tanner) | 14-45 (hits outside it) | 79 | 39.9-41.2 | -135, 1864 to 281, 1570 | tiktok_full |
| `sf-motorway` | by its name: motorway | Lamborghini Gallardo LP560-4 | 0-40 | 74 | 2.1-2.7 | -1706, -4090 to -1769, -3634 | fast |
| `sf-downhill` | by its name: a street downhill | Dodge Challenger R/T (Tanner) | 0-40 | 107 | 2.9-4.5, 5.0-6.2, 1.4-2.5 | -672, 2788 to 120, 2572 |  |
| `sf-bay` | by its name: road by the bay | Dodge Challenger R/T (Tanner) | 0-20 | 37 | - | -2560, -1150 to -2520, -1157 |  |
| `r-08` |  | Shelby Cobra 427 | 0-14 | 114 | 9.7-11.6, 2.5-3.6, 1.2-2.0 | -672, 2788 to -459, 2747 | calm, tiktok_full, weather |
| `p-08` |  | Shelby Cobra 427 | 0-20 | 110 | 10.8-12.2, 2.5-3.6, 1.2-2.0 | -672, 2788 to -407, 2873 | calm, tiktok_full, weather |
| `r-06` |  | Dodge Challenger R/T (Tanner) | 0-14 | 109 | 3.0-4.4, 1.6-2.4 | -1000, -100 to -1181, -113 | calm, tiktok_full, weather |
| `p-15` |  | Dodge Challenger R/T (Tanner) | 0-20 | 109 | 13.8-15.8 | -17, 2620 to 308, 2457 | calm, tiktok_full, weather |
| `p-14` |  | Ford GT | 0-20 | 120 | 6.1-7.6 | -235, 2689 to 22, 2907 | calm, tiktok_full, weather |
| `q-14` |  | Ford GT | 0-16 | 116 | 5.7-7.1 | -235, 2689 to 15, 2892 | calm, tiktok_full, weather |
| `v2-g17` |  | Dodge Challenger R/T (Tanner) | 0-18 | 104 | 9.4-11.6, 7.0-8.8, 1.9-3.2 | -1600, 1100 to -1651, 1182 | fast, weather |
| `v2-p3` |  | Dodge Challenger R/T (Tanner) | 0-30 | 116 | 2.9-4.4, 4.9-6.1, 1.4-2.5 | -672, 2788 to -82, 2642 | fast, weather |
| `v2-g20` |  | Dodge Challenger R/T (Tanner) | 0-13 (hits outside it) | 115 | 3.0-4.9, 5.4-6.8, 7.2-8.0 | -1000, -100 to -951, -124 | fast, weather |
| `v2-g25` |  | Dodge Challenger R/T (Tanner) | 0-18 | 116 | 8.4-10.9, 11.4-12.2, 1.6-2.1 | -400, -100 to -564, 68 | fast, weather |
| `v2-p6` |  | Dodge Challenger R/T (Tanner) | 0-20 (hits outside it) | 117 | 18.1-19.8, 2.0-3.0, 3.8-4.8 | -4265, 1248 to -3988, 1296 | fast, weather |
| `r-01` |  | Dodge Challenger R/T (Tanner) | 0-14 | 109 | 3.0-4.1, 4.6-5.4, 1.7-2.5 | -3885, 1349 to -3728, 1325 | calm, weather |
| `v2-g28` |  | Dodge Challenger R/T (Tanner) | 0-18 | 116 | 1.8-4.4 | -400, 1700 to -663, 1785 | fast, weather |
| `p-19` |  | RUF CTR Yellow Bird | 0-20 | 111 | 6.2-7.9, 1.9-2.4 | 281, 1570 to 559, 1505 | calm, tiktok_full |
| `p-07` |  | RUF CTR Yellow Bird | 0-20 | 110 | 1.5-3.6 | -832, -170 to -1145, -123 | calm, weather |
| `v2-g34` |  | Dodge Challenger R/T (Tanner) | 0-18 | 117 | 2.0-4.0 | 200, 2300 to 398, 2569 | fast, weather |
| `v2-p5` |  | Dodge Challenger R/T (Tanner) | 0-30 | 117 | 3.0-4.1, 1.6-2.5 | -3045, -979 to -2920, -1628 | fast, weather |
| `q-10` |  | Pagani Zonda Cinque | 0-16 | 111 | 1.4-1.9 | -400, 1700 to -781, 1800 | calm, tiktok_full |
| `q-09` |  | Dodge Challenger R/T (Tanner) | 0-16 | 109 | 13.3-13.7 | -433, 2009 to -176, 1877 | calm, tiktok_full |
| `p-05` |  | Lamborghini Countach LP400S | 0-20 | 110 | - | -972, 1324 to -1111, 946 | calm, tiktok_full |
| `v2-p1` |  | Dodge Challenger R/T (Tanner) | 0-25 (hits outside it) | 117 | - | -320, 1948 to 279, 1577 | fast, weather |
| `v2-p8` |  | Dodge Challenger R/T (Tanner) | 16-30 (hits outside it) | 116 | - | -280, 142 to -332, 30 | fast, weather |
| `m-01` |  | Dodge Challenger R/T (Tanner) | 0-16 | 91 | 2.0-4.1, 10.8-12.7, 8.4-9.8 | -3885, 1349 to -3891, 1346 | weather |
| `q-06` |  | Dodge Challenger R/T (Tanner) | 0-16 | 109 | 3.0-4.4, 1.6-2.4 | -1000, -100 to -1331, -117 | calm |
| `m-12` |  | Dodge Challenger R/T (Tanner) | 0-14 (hits outside it) | 116 | 14.2-14.4 | -385, -94 to -333, 40 | weather |
| `m-22` |  | Pagani Zonda Cinque | 8-16 (hits outside it) | 118 | 7.6-7.8 | -783, 915 to -940, 940 | weather |
| `v2-p2` |  | Dodge Challenger R/T (Tanner) | 3-16 (hits outside it) | 116 | - | -985, 1314 to -1041, 1078 | fast |
| `hills` |  | Dodge Challenger R/T (Tanner) | 0-22 (hits outside it) | 111 | 19.9-21.8, 2.0-3.0, 3.8-4.8 | -4265, 1248 to -3873, 1266 |  |
| `3` |  | Dodge Challenger R/T (Tanner) | 10-40 (hits outside it) | 83 | 11.0-12.4, 38.7-40.0, 37.1-38.1 | -174, 1876 to 4, 2081 |  |
| `v2-car215` |  | Lamborghini Miura | 0-11 | 103 | 2.7-3.9, 4.3-5.3, 1.4-2.2 | -3045, -979 to -3005, -1154 |  |
| `v2-car232` |  | Pagani Zonda Cinque | 0-11 | 107 | 2.7-3.9, 4.3-5.3, 1.4-2.2 | -3045, -979 to -3004, -1162 |  |
| `q-08` |  | Shelby Cobra 427 | 0-16 | 112 | 2.5-3.6, 1.2-2.0, 4.0-4.6 | -672, 2788 to -408, 2877 |  |
| `v2-car248` |  | Shelby Cobra 427 | 0-11 | 103 | 2.6-3.7, 1.3-2.2, 4.0-4.7 | -3045, -979 to -3003, -1167 |  |
| `p-13` |  | Dodge Challenger R/T (Tanner) | 0-20 | 122 | 17.0-18.9, 8.4-8.9 | -327, 64 to -67, 128 |  |
| `p-06` |  | Dodge Challenger R/T (Tanner) | 0-20 | 109 | 3.0-4.4, 1.6-2.4 | -1000, -100 to -1332, -116 |  |
| `n-06` |  | Dodge Challenger R/T (Tanner) | 0-24 | 116 | 3.0-4.1, 1.6-2.4 | -1000, -100 to -1348, -119 |  |
| `n-08` |  | Shelby Cobra 427 | 0-20 (hits outside it) | 93 | 18.2-19.2, 1.2-2.0 | -672, 2788 to -441, 2750 |  |

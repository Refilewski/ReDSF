# Effects

Effects of a clip in `cut` (and in a plan). All are over within a quarter of a second, a clip shorter than that gets them faster:

| Field | What is seen |
|---|---|
| `hit`, `pump` | the zoom jumps on the cut; and again at the given seconds (in a plan: beats) |
| `spin` 15 to 40, `whip`, `leave` -1 to 1 | comes in turned; is thrown in, or out, sideways. Blurred, the edges are reflections. `leave` and the next clip's `whip` with the same sign make one movement |
| `split` 0 to 2, `negative` seconds, `flash`, `tremble` | red and blue apart; inverted colours (0.034 = two pictures); white light; shaking |
| in a plan only: `back`, `pace` of a shot | backwards; slow motion, 0.06 = time stands still while the camera goes round |

`rebase/film/plans/weather.py` shows what a wild edit is made of: time stopped in a drift, the same quarter of a beat four times, one drift that goes on while weather and style change every half beat, a bar of quarter beats at the end. Same effect twice in a row looks like a fault: take them by turns.

- **The user's own ready effects** (user, 2026-12-30): `%USERPROFILE%/Documents/Davinci Resolve`, about 470 Fusion `.setting` files, transitions and sounds. Look there before making an effect: `Refil/impact1` to `impact4`, `inne/DAVINCI` (`PeeJ_*` shakes, glows), `inne/Presets/Transitions`, `inne/Presets/SFX`, `inne/supercut_FX`. Search by name, do not read everything. Read only: use a copy or import, change nothing there. They are other people's packs: never into the repository or a package. `.ffx` and `.aep` are for After Effects and do not work in Resolve; some `.setting` files may need plugins or the paid version, so look at the picture after adding one. Not tried through `dsf-resolve` yet. Captions, logo and signs stay from `captions.py`.

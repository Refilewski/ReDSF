# Cameras

Old chapter: 1.3. Facts: ../CONTROLS.md, ../compare.md.

- [~] **Cameras of the car as a test against the game** (2026-12-28, `python rebase/compare/pair.py cameras`, `again` = without the game; numbers in `../compare.md`). All tests have run since (2026-12-28), and measuring again gave the same numbers. **Next step**: what is left while looking around: the bumper looking back 15 cm, the chase camera looking back during a crash up to 53 cm
- [~] All cameras of the game 1:1 (details below); chase, bonnet, bumper, driver's eyes, looking back, ram and boost written
- [ ] **Cinema camera** (the user, 2026-12-28): while driving, a camera that changes by itself from shot to shot. Not there yet: only films have such shots (`film.rs`, `studio.rs`; they can be used for it). Read 2026-12-29: the replay has a camera with 12 modes (0x73CE90), of which 2 to 5 are the cameras of the car; one that changes by itself while driving was not found, but not all of the camera code was searched
- [ ] Hands on the wheel in the driver's eyes and the instruments in the cabin (the mirror of the bonnet camera: look up first whether the original has one)

## All cameras of the game

**All cameras of the game 1:1** (the user, 2026-12-28: "for later"): every view of the car (chase, further chase, bonnet, bumper, the driver's eyes), looking left, right and back, the camera of the ram, jumps, hard hits and Shift, the replay, the helicopter. Done on 2026-12-28: chase, bonnet, bumper, ram, boost (measured), the driver's eyes with their sides, back from the bonnet, the bumper and the eyes (read in the program; the eye agrees with a measurement) (`camera.rs`, `../physics.md`). The sway of the bonnet, the driver's head and blows are written and measured (2026-12-28). Left: further chase, jumps, up to 0.4 degrees of the chase camera's direction after a blow, blows in films (`Vehicle::knock` is not in a take), replay, helicopter.
Where to begin: `visuals/camera/` in the game's scripts (`camera_functions.lua`, `cameraselection.lua`, `intelligentcamera/`), then `find Camera_` and `live` of `dsf-code`, then `photos` of `dsf-pair` side by side.

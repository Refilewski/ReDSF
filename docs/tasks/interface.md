# Interface

Old chapter: 1.6. Facts: ../FORMATS.md (Interface).

- [~] **The interface 1:1 with the game, its animations too** (the user, 2026-12-28: "Dokładny obraz to ui 1:1 z animacjami i wszystkim takim samym", the exact picture is the UI 1:1 with animations and everything the same). Read from the game's files, not drawn again by hand; this replaces our own drawings of instruments, maps, Shift and menus
  How: `../FORMATS.md`, "Interface"; reader and pattern `rebase/ui/`, player `rebase/engine/src/scenes.rs`. In this order:
  - [ ] Money, tokens, challenges, LOSE THE COPS (`mission_*`, `dare_*`, `prompt_*`)
  - [ ] The pause menu and the main menu (`Pause`/`PauseMenu`, `Main`/`Main Menu`) **only in Original and Console. Modern keeps our new menu, the user likes it** (2026-12-28: "A Nowy Styl menu pauzy zostaw do modern tbh podoba mi się")
  - [ ] Left out by the reader: objects with a camera of their own (3D), tracks that change a picture or a text (1785), colours of single corners (channels 140-171), the grain over the menus
- [ ] Signs of activities, challenges and dares in Shift and on the map: blue to do, white done. Their 166 places are in the game's scripts (`progression/data/`). Only when they can be played
- [ ] The full map in the pause menu with legend and filters (`map.png`, `pause-map.png`), dirt roads brown on the maps, the slanted panel with the points of a chase (`boost.png`), the garage's shop with upgrades (`garage-*.png`), statistics, the look of the menus
- [ ] The rest of the game's interface
- [ ] The flashes of the minimap's frame: waits for 1.10 (looked at 2026-12-31). Only a mission ("Exposition takedown the getaway") and the start of a chapter switch them on (`iMinimap_flash`, see the item there, `../WORLD.md`), and the engine has neither yet; free driving and chases never flash, so ours already matches there. Their look and timing are the game's scenes `minimap_flash_*`, for `scenes.rs` to play when a mission calls them, not to be drawn by hand

- [ ] HINT: shining also in missions and dares when they exist, its way out (`focus_outro`); it should shine when the instruments come back after the camera of the chase

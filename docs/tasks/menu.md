# Small things in the menu

Old chapter: 2.2. Facts: ../CONTROLS.md, ../SYSTEMS.md.

- [~] **Dev menu, Modern and Original** (the user, 2027-01-01: "chcę takie menu, dev menu chcę modern i original", "Najlepiej jakbyś znalazł dev menu w kodzie gry", like https://github.com/Yeethan69/DriverSF; no licence, no code from it). Works, see `../DONE.md`; the user has not tried it yet. Left: the systems below
  - It is the makers' own menu: pages, names and explanations come out of the player's `gamepausemenu.lua` (`src/missions/devmenu.rs`), what an entry does here is in `does` of `src/menu/dev.rs`. 47 pages; 137 entries do something (88 of them cutscenes), 131 are grey and name the missing system. The running original has 71 pages: the other 24 are made by `progressionsystem.lua` (missions, activities, challenges), not read yet
  - Ours, not the game's: Modern, the page rolls after 18 rows, the value after "Info", the place of the pictures a second. Original: title "/Dev" and the blue panel are from the user's picture, in no file of the game
  - Opening a cutscene needs a moment of driving first, as the film editor does

- [x] 2027-01-01. **"Play game" in both menus** (the user: "jak jest granie to masz graj nowa gra nowa gra+ chyba i freeplay"): Free play goes on with what was earned; New game begins it from nothing in the first car; New Game+ keeps money, garages, cars and upgrades, tokens and dares are to be won again. A question comes first, the old progress stays as `save/progress-1.txt` and on. `goals/fresh.rs`, `check_play.py`. Ours: the original goes straight on from "Story" and has no New Game+
  - [ ] Once the story can be played, New game has to begin it; until then the page says that it cannot

## Missing systems

The user, 2027-01-01: "Zapisz jakich systemów brakuje też żebyśmy wiedzieli co robić". What the dev menu of the original can start and ReDSF cannot. When one is done, give its entry a deed in `does`.

| System | Entries that wait for it | Where it belongs |
|---|---|---|
| Missions of the story, choice of the chapter | Missions, Chapter select, Restart and quit Current Mission (these two work in a dare) | `story.md` |
| Activities; challenges; tutorials | Activities, Challenges, Tutorials | `story.md`, `interface.md` |
| Winning or losing at a word | Complete, Fail Current Mission, Complete Current Dare | `story.md` |
| Evidence board | Evidence Board | `story.md` |
| What Tanner and Jones say while driving | LIAB pages, Commentary | `story.md` |
| Test scenes kept loaded, traffic of the cutscenes | Preloaded Cut Scenes, Load cutscene traffic | `story.md` |
| Earned willpower, as a list | Willpower Options | `interface.md` |
| Boost for each kind of car, 6 kinds and 3 levels | Car Type Abilities | driving |
| Ranges of Shift, 150 to 2000 m; what they change is not measured | Zap options | Shift |
| More kinds of drivers: fast, racer, police, angry police, bus | AI (only the calm driver works) | traffic |
| Signs of the postcards, 28 places are in the script | Toggle postcard locations | `interface.md` |
| Light trails, flash when overtaking, pictures within the picture | Visuals | picture |
| List of adverts | Advert Preview | city |
| Online play: modes, progress, Party Bus | Online pages, Network Debug, Skip Current Game | none yet |
| The makers' measuring tools: processor log, counters, gamma, hidden parts of the city | Debug Commands, Visuals | ours are `../CONTROLS.md` |
| New start of force feedback | ForceFeedback reset | wheel |

## Other small things

- [x] 2027-01-01. **"tam gdzie freeplaya nie ma to wywalić garaż w GUI itp"** (the user, 2027-01-01): in a mission, dare or activity the menus show no garage and nothing else that belongs to free driving only
  - The Original menu takes the game's own row lists, as its script chooses them (`setPauseMenu`): free driving 3, missions of the first chapter 1, activities 4, dares 5 (`scenes/pause.rs`). The first chapter shows no money. Garages, tokens and other events are off the map and the city in missions and activities; a dare keeps the garages, as the original does
  - Modern: Start again, Leave the mission / activity / dare instead of cars, garages, places, Shift and repair. Esc opens the menu while an event is played; before it left the event at once. Checked by `compare/plays/menu_mission.play`
  - Different from the original: there the menu cannot be opened during 3, 2, 1. The Original list of the first chapter has no row to restart or to leave the mission (so in the game too); QUIT TO MAIN MENU leaves it
- [ ] Very wide screens (21:9, 32:9) and where the instruments stand on them
- [ ] Own music from a folder (MP3, FLAC, OGG)
- [ ] Distance, height and angle of the cameras in the menu
- [ ] The whole menu tried on a television; colour of the interface
- [x] 2027-01-01. **"do mod sdk dodać ui framework itp"** (the user, 2027-01-01): scripts of mods draw own panels, texts, bars, pictures, buttons and menus, with keyboard, mouse and pad: the orders `ui.…`, `../SDK.md`, "An interface of its own"; example `rebase/sdk/scripts/ui`. Not tried: a real pad, VR, touch screens
- [ ] Mods (tools: `../SDK.md`): an order chosen by the user, sounds, models
- [ ] **Script for sharper makers' badges** (naymapl writes it, 2026-12-28): makes `badges.png` from the player's own game files at the installation or the first start; the file itself never goes into the repository (rule 11 of `../../AGENTS.md`)
- [ ] A mirror that shows what is behind, if the original has none (1.3)

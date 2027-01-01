# Money, garages, tokens

Old chapter: 1.7. Facts: ../WORLD.md (Tokens, garages, money, the map).

- [ ] **Sign of a film token: what is left** (its second layer is built, 2026-12-30, `../WORLD.md`, "Signs and panel"): the soft light around the clapper board, and what lies behind the sign is not bent, only the sign itself (that needs a copy of the finished picture); the drift of the waves by 0.045 is read from the material, only that of the specks is measured; whether it fades in the distance

- [~] Garages pay for the share of cars owned too, more with the upgrade, and not during chases (read 2026-12-29: `../WORLD.md`, "What the garages pay in the game"). Done 2026-12-31 (`Progress::rate`, `earn`; test `garages_pay_for_the_share_of_cars`): 100 a minute a garage, 150 a full tenth of the shop's cars bought, 75 below the first, nothing during a chase, looked at again after 2 s. Left: the upgrade for income (needs the upgrades; its factor for the garages' part is unread), nothing after 45 minutes without a change of the car's state (which state is not written down), whether "all cars" is the shop's list and whether the game's own first cars count (ours counts only bought ones and pays nothing for none), not measured in the running game
- [ ] Garages: their upgrades; tokens: the challenges behind them (their titles are shown since 2026-12-29)
- [ ] Buying the two upgrades of the boost and the ram (size and refill, three levels each; the numbers are in the game's scripts and work already, chosen in the menu)
- [ ] Money for driving measured in the running game: limits and sums (read from the program until now); under a trailer is missing

- [~] **An escape from the police pays willpower** (built 2026-12-31, `police.rs` `Police::pays`, paid in `patrol.rs`, test `an_escape_pays_less_the_longer_it_takes`): from 1000 one less every 29/120 s while the police are near, down to 250, standing still while the player gets away; caught pays nothing. Left: always chapter 1's numbers (ours has no story yet); the message shows the sum since 2026-12-31 ("You got away    +1 000", the first part translated); not tried in a real chase in the window (a script cannot make the player get away: the police send new cars)

- [~] **Garages 1:1** (the user, 2027-01-01: "odtworzenie garazy 1:1 te takie kolko blekitne do naprawy ui wchodzenie do garazu z shifta tez i ui w garazu i dzwieki"). Merged on 2027-01-01 (Codex, then Claude): ring, repair, entry from the road and from Shift, purchase, pages, sounds, quieter songs, 20 exits with the barrier. Read from the files and the program, **nothing measured in the running game yet**. Evidence and the list of what to measure: `../ReDSF-codex-garage/FINDINGS.md`. Left:
  - the price on the card of a car is cut off; the arrow "you are here" on the jump page is hidden, its place is not read
  - the purchase window comes at once (game: after 0.3 s, its buttons after 0.9 s); an exit is skipped with one press at once (game: after 240 steps, two presses)
  - a jump from Shift without choosing a car sets level 1, the game 2
  - Challenges and Thrill Cam are pages only
  - no test: end of a chase at the exit, sound of the car in the exit scene, sound afterwards. Nobody has listened to the sounds
  - a debug build stops at `--shot` with an overflow in `main.rs` (not from this work)
  - put the new build into the two installations in `test` on the desktop, after the checkpoints are merged too

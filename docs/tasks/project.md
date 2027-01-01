# The project around the engine

Old chapter: part 3. Facts: ../engine.md, ../telemetry.md, ../discord.md.

- **GitHub builds nothing for now** (the user, 2026-12-31: the time for Actions is used up): build and test on this computer, start no workflow until the user says that there is time again. A workflow that tests every push was agreed to and waits for that. How a release is made meanwhile: the skill `redsf-release`. Looked up the same day: GitHub's own page says that its standard machines are free for public repositories, ours is public, `build.yml` uses only standard ones, and the last run (2026-12-30) went well. So the limit may belong to something else; the user decides
- **Decided on 2026-12-31**: a release when something is ready, no fixed rhythm; no key of our own for updates and no certificate for Windows for now; no next big feature chosen, dares were not agreed to

- [~] **Anonymous telemetry to Discord after a yes on the first screen, and crash logs** (the user, 2026-12-28). Written, tested and on (`#reports`, worker `redsf-reports`), not judged. In the hands of players since 0.1.2 r1, `../faq.md` says what is sent. How: `../telemetry.md`
- [~] **A Discord server for ReDSF** (the user, 2026-12-28). Made: roles, channels, tags, the first batch of findings and the list of missing pictures of the interface (`../discord.md`, `tools/redsf_bot.py`). The bot's MCP is `@discord-mcp/cli` 0.34.1 in `C:\discord-mcp` (the user: it stays there, never delete it). Also there: example posts, 56 pictures of the interface, the icon, `#donate`, the welcome screen, the onboarding, the news channels (the user switched "Community" on). The welcome and the rules are posted, the invite stands in `../README.md`, `#faq` comes from `../faq.md`, `#download` from the latest release. Left: the user puts the invite under the film on YouTube. Later: GitHub's releases into `#updates`, the forums joined with a ReDSF website as on FH2Mods
- [ ] Testers with more GeForces (RTX 4080 runs), newer Intel cards (HD 630 runs on Linux), a Steam Deck, ARM64, a wheel, a Hall keyboard, an Xbox pad and a DualSense (`../SYSTEMS.md`, `../CONTROLS.md`)
- [~] **A program that updates itself** (the user, 2026-12-29). Written and tested without the internet: `../engine.md`, "New versions". Works with the real release 0.1.4. Left: Linux, a signature of our own, what is new shown in the menu
- [ ] **A package for Arch Linux** (the user, 2026-12-29: "sudo pacman"): a `PKGBUILD` that takes the release from GitHub. `makepkg -si` or `sudo pacman -U redsf-*.pkg.tar.zst` work with it at once; `sudo pacman -S redsf` only with a repository of our own that the player adds to `pacman.conf` (signed), and the AUR needs a helper such as `yay`. The program has to keep settings, logs and mods in the home folder then, not beside itself. The licence forbids others to publish it, so only the author puts it there. Later: `.deb`, Flatpak
- [~] **ReDSF as an app for Android** (the user, 2026-12-31, for their own phone): one APK with the game's files, never published. Works on the virtual phone: `../SYSTEMS.md`, "ReDSF as an app for Android"; check: `rebase/engine/android/check.py`. Left: a real phone (Turnip, speed, heat, memory, sound, whether the buttons lie well under the thumbs)
- [~] Android through GameNative and Winlator: a folder with the Windows program and the game's files is ready beside the repository (`ReDSF-telefon/GameNative`), not tried on a phone
- Put aside at the user's word: VR (`../SYSTEMS.md`, "VR"), only when the user asks again
- [ ] Pictures of the real game still missing: damaged cars from near (the other 54 are on the user's disk, `D:\Windows\Pictures\Screenshots\driver-reference`, never in the repository)

Before any download: say what, from where, how big and under which licence, and wait for the user's yes. Long work on the graphics card only in small batches and after asking (it crashed the driver once).

## Faster work: what was looked up on 2026-12-31

Done: `incremental` for our own builds (a changed line: 29 s before, 9 now; the 21 scripts of `try.py` give the same results to the letter) and `cargo check` first (1.3 s).

Worth it, not begun:

- [x] 2027-01-01. **Shaders on several threads at the first start**, and the rest of the loading beside them: 8.8 -> 4.5 s with empty caches (`../engine.md`). Left: `light.comp.trace` takes 3 s by itself
- [ ] **rust-analyzer for Claude Code** (a download: `rustup component add rust-analyzer`, then the plugin `rust-analyzer-lsp` of Anthropic): mistakes show right after an edit, and a definition is found by its name instead of a search through 2.4 MB of dense code. It takes memory; if it is too much, `/plugin disable`
- [ ] **Ruff** for the 98 Python scripts, which nothing checks today (a download, for example `uvx ruff check`): only the rules for real mistakes, not for style
- [ ] **Linux packages on this computer**, only if GitHub stays closed: an Ubuntu 22.04 container in Docker (installed, but not running) with the shaders already compiled here; the compiler for ARM64 comes from Ubuntu. A download of an image, Rust and compilers
- [ ] **Radeon GPU Profiler** 2.7 (knows the RX 9070): where the card's time goes inside one shader. A download, only when the picture has to become faster
- [ ] `try.py`: 96 % of its time is loading the game anew for each script. Eight at a time instead of four: 16.6 instead of 21.6 s, but 8 GB of memory

Looked at and left out:

- `rust-lld` as linker: with `incremental` no difference (9.1 and 9.0 s)
- `cargo-nextest`: its own page says that it is slower on Windows, one process for each test
- `sccache`: does not keep incremental builds. Cranelift: only in the nightly Rust, slower programs
- `wasmtime` instead of `wasmi`: faster for heavy scripts, but far larger, and scripts of mods are small; `wasmi` 2.0 is the newest
- New versions: `mlua`, `wasmi`, `rfd` and `winit` are the newest ones (winit 0.31 is a beta). 13 small ones of other people's libraries have repairs (`cargo update`), for the next release
- Slang instead of `glslc`: a second language for 57 shaders and nothing gained

Sources: [GitHub on what is free](https://docs.github.com/en/billing/concepts/product-billing/github-actions), [Claude Code and language servers](https://code.claude.com/docs/en/plugins/code-intelligence.md), [profiles of Cargo](https://doc.rust-lang.org/cargo/reference/profiles.html), [nextest on Windows](https://nexte.st/docs/installation/windows/), [RGP](https://gpuopen.com/rgp/)

## Left over from two reviews of 2026-12-30

Of commit 82d43c3; (M) measured, (R) read, (A) assumption. None of it was asked for yet.

**Tests and building**

- [ ] A workflow for every push and pull request, when there is time on GitHub again: Linux, `python tools/dev.py check`, `cargo test --release --locked --lib`, at first without blocking; `contents: read` and no secrets, because it runs strangers' code. Move the actions to versions for Node 24, pin them to a commit. The `glslc` 2023.8 of Ubuntu 24.04 compiled all 68 shaders (M); whether they are right on a card is not known
- [ ] About 30 of the 200 tests of the library look for the game, do not find it and pass without a check (M). Mark them `#[ignore = "needs the game"]` and let `test.py` run them too
- [ ] `rebase/test.py` runs only on Windows (`.exe`, PowerShell, `taskkill`); `dev.py`, `dev.py check` and `try.py` run on Linux too
- [ ] No tests: `pilot.rs`, `patrol.rs`, `litter.rs`, `collision.rs`, `vorbis.rs`, `modding.rs`, `troupe.rs`, `math.rs`: pure logic, could be tested with made-up data
- [ ] `cargo audit` was not run (not installed). Clippy: no errors since 2026-12-31, about 290 warnings, not to be repaired all at once
- [ ] The new rules and skills tried on three finished tasks from the history, once with the old files and once with the new ones: solved as well, with fewer tokens?
- [ ] What must never fail as settings instead of sentences: ask before `git commit`, `git push`, `gh release`; refuse to write into the game's folder (`.claude/settings.json`; only Claude Code obeys it)

**A download one can trust**

- [ ] The checksum of an update comes from the same answer of GitHub as the file (`update.rs`), so whoever takes over the account can send every player a program. A key that never lies on GitHub would sign the list (the user, 2026-12-31: not for now)
- [ ] A new version that dies at its start does not go back by itself: after an exchange it should have to say "I drew a picture", otherwise the old one returns at the second start
- [ ] Certificate for Windows (the user, 2026-12-31: not for now). Read: Microsoft's Artifact Signing takes private persons only from the USA and Canada; Certum sells one to private persons for 49 euro and wants the page of the project; the warning stays until a file has enough downloads

**Easier to help**

- [ ] CONTRIBUTING on one page: what is wanted, the tests that need no game, one subject for each pull request, no files of the game. SECURITY with a private way
- [ ] A form for reports that asks for version, card, driver and log, and a button in the program that copies a cleaned log (`telemetry.rs` can clean it already): logs that players attach by hand show the full path of their folders
- [ ] The detailed log lists hundreds of `cull.comp 0.00` for each of the first five pictures (`gpu.rs`): one line for each kind of shader

- [ ] **32-bit and Windows 7** (the user, 2026-12-31: "ja bym dodal jeszcze obsluge starszych vulkanow i 32x"). Vulkan 1.2 is done (`../DONE.md`). *From memory, check:* 32-bit drivers of NVIDIA and AMD ended about 2018 with Vulkan 1.1, below what the engine needs, so a 32-bit program would run nearly nowhere; a 64-bit Windows runs today's program. Work it would take: handles in `vk.rs` are 64 bits wide, calls in `blank.rs`. Windows 7 and 8: Rust has the target `x86_64-win7-windows-msvc`, but its library has to be built here (`rust-src`, a download: ask first), and winit has to work there. Recommended: no 32 bits; Windows 7 only when a player asks
- [ ] **"A na końcu commit push nowy release I edit readme z nowymi rzeczami"** (the user, 2027-01-01): after the police, the traffic and the people

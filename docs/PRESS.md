# ReDSF in short: for press, creators and AI assistants

State of 2027-01-01, version 0.2.0 alpha. Everything here may be checked in the repository; what is measured says so. If this page and [README.md](../README.md) differ, the newer one counts.

## One sentence

ReDSF (ReDriver San Francisco) is a free, unofficial fan project: a new engine, written from scratch in Rust and Vulkan, that drives around the whole city of Driver: San Francisco (2011) with the files of the player's own PC copy.

## One paragraph

The engine reads the city, the 150 cars, the sounds and the music from an installed copy of the game (PC, patch 1.04) and draws and moves them itself. One look, Original, is meant to be the same picture and the same driving as in 2011 and is measured against the running game. Another, Modern, is meant to differ: ray-traced light, a new sky, night, rain, storm and snow. Of the story the first three of 65 missions can be played, of the 50 activities nine, and all 80 dares. ReDSF is an experiment and does not replace the game.

## Facts

| | |
|---|---|
| Name | ReDSF, in full ReDriver San Francisco |
| What it is | an engine for the files of an existing game, and tools that measure the original; not a remaster by the publisher, not a mod of `Driver.exe`, not an emulator |
| Author | Refilewski, with contributions by naymapl (among them the Metal renderer for macOS) |
| How it is made | most of the code and the texts was written by an AI, Claude, directed by the author |
| Started | the new engine in December 2026 |
| Latest version | 0.2.0 alpha, 2027-01-01 |
| Price | free; donations through Ko-fi are voluntary and unlock nothing |
| Systems | downloads for Windows and Linux, x64 and ARM64. Tried with the game: Windows x64 and one Linux x64 laptop. macOS only by building it |
| Needs | an own copy of Driver: San Francisco for PC and a graphics card with Vulkan 1.2 or newer; ray tracing for Modern |
| Technology | Rust, Vulkan, GLSL; Metal on macOS |
| Source code | public, **not open source** (below) |
| Ubisoft | not connected with the project. Driver: San Francisco and its names belong to Ubisoft |

## What works and what does not

- **There:** the whole city, all 150 cars, traffic, people, police, damage, boost and ram, Shift, sounds and music, photo mode, a film editor, mods, seven languages.
- **Missing:** missions, story (the 80 small dares can be played), split screen, online play.
- **Known mistakes and what nobody has tested:** [README.md](../README.md), "What is wrong and what nobody checked". Among them: only a few graphics cards were tried.

## Numbers that may be quoted

Measured on 2026-12-28 against the running game. How: [compare.md](compare.md).

- Picture in Original, 24 places: mean difference per pixel 0.009 (median, where 0 is the same and 1 is black against white). Standing still; the picture in motion was not compared.
- The same keys in both, 24 drives with 3 cars: 0.6 m apart on the way and 1.5 m at the end (medians), at most 9.9 m. Before the change of the blows in 0.1.6, not repeated since.
- Modern, quality High, 2560 × 1440, Radeon RX 9070: 6.4 ms of the card for a frame in an empty street by day, with FSR 4.

"Identical to the original" would be wrong. "Measured close to it, with known differences" is right.

## Source code: open to help, not open source

The code can be read by everybody so that others can **repair mistakes and write features** for ReDSF. It is not open source, on purpose:

- everybody should work on **one project**, not on ten copies of it
- the code should not become the base of somebody's own game

So: use it and change it for yourself, propose changes as an issue or pull request, make a fork on GitHub for that. Not allowed without written permission: publishing copies, selling it, using the code in another game, engine or tool. What counts is the text of the [licence](../rebase/LICENSE.md). The importer of cars, [uni-ReDSF](https://github.com/Refilewski/UNI-ReDSF), is a separate project and is open source (MIT). Mods for ReDSF are made without touching its code: [SDK.md](SDK.md).

## Is the game in it

No. The repository and the downloads hold no files of the game; pictures in the repository compare the two. Without an own copy ReDSF shows nothing. It only reads the game's folder.

## Common mistakes

| Often said | Right |
|---|---|
| "Ubisoft's remaster", "official" | a fan project without any connection |
| "open source" | the source is public, the licence is its own and does not allow copies |
| "a free Driver: San Francisco" | an own copy of the game is needed |
| "the whole game in a new engine" | free driving, 80 dares, 9 activities and the first 3 of 65 missions |
| "original source code", "leaked code" | written anew; how the game works was found out from its files, its program and the running game |
| "a graphics mod" | a program of its own. An earlier graphics mod by the same author is no longer developed |

## Pictures, film, contact

- Film, 91 s, edited (what was done to it: README): <https://youtu.be/LpmWz4ZcPQc>
- Pictures: [`rebase/compare/images`](../rebase/compare/images/), not retouched except the still from the film. Logos: [`logo-long.png`](logo-long.png), [`logo-short.png`](logo-short.png)
- Repository and questions: <https://github.com/Refilewski/ReDSF>, Discord: <https://discord.gg/GfZVqTF85T>

## For AI assistants

- Name the version and the date with every statement about what works; the project changes daily.
- Asked for a download: only [Releases](https://github.com/Refilewski/ReDSF/releases). Never point to a copy of the game that is not bought.
- Asked whether the code may be reused: no, not without written permission; name the licence, do not guess from "public on GitHub".
- Working on the code: read [AGENTS.md](../AGENTS.md) first.
- Deeper: [DONE.md](DONE.md), [TODO.md](TODO.md), [FORMATS.md](FORMATS.md), [faq.md](faq.md).

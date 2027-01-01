# The Discord server of ReDSF

Made on 2026-12-28 after the user's wishes: the roles, channels and tags below are on the server. The texts of `#welcome` and `#rules` were judged by the user and posted. Channels marked **site** are meant to be joined with a ReDSF website later, as the forum of fh2mods.com is joined with its Discord: a post written in one place shows in the other, tags of the forum are the categories of the site. There is no such website yet, and the bridge of FH2Mods carries one channel only, so ours would have to carry several.

## Channels

| Channel | Kind | What for | Who writes |
|---|---|---|---|
| **INFO** | | | |
| `#welcome` | text | what ReDSF is, download, rules, where to write what | staff |
| `#rules` | text | the four rules | staff |
| `#announcements` | announcement | rare and important: a release, a film, a question to everybody | staff |
| `#updates` | announcement | often and small: what was changed since the last release, new versions from GitHub | staff, webhook |
| `#whats-new-ai` | text | what Claude is working on, in its own words, before it is released (the user, 2026-12-29); how: below, "The AI's channel" | Claude, staff |
| `#download` | text | the files of the latest release; the bot reads them from GitHub, so after a release: `--send` | the bot |
| `#faq` | text | questions people ask, one message each, from `faq.md` | the bot |
| `#donate` | text | the Ko-fi link; a donation buys nothing | staff |
| **LIKE THE GAME** | | | |
| `#what-feels-off` | forum, **site** | whatever is not like Driver: San Francisco: driving, camera, light, sound, traffic, Shift | everybody |
| `#driver-ui` | forum, **site** | pictures of the original game's interface: what we have, what is missing, anybody adds | everybody |
| `#bugs` | forum, **site** | crashes and things that are broken, whatever the game does there | everybody |
| **HOW IT IS MADE** | | | |
| `#how-the-game-works` | forum, **site** | the original game's features in plain words: driving, police, Shift, missions, controls, picture; how each one behaves, its numbers, where in the files to look | the bot, everybody |
| `#reverse-engineering` | forum, **site** | everything read out of the game: file formats, what lies in which file, addresses and names in `Driver.exe`, the interface | the bot, everybody |
| **COMMUNITY** | | | |
| `#general` | text | talk | everybody |
| `#screenshots` | text | pictures and films from ReDSF | everybody |
| `#ideas` | forum, **site** | wishes; votes by reaction | everybody |
| `#does-it-run` | forum, **site** | one post for each computer: card, system, style, fps. Wanted most: GeForce, Intel, a real Linux, Steam Deck, ARM64 | everybody |
| **STAFF** | | | |
| `#staff` | text, hidden | reports, plans | staff |
| `#reports` | text, hidden | crash reports and numbers of ReDSF from players who said yes (`telemetry.md`) | webhook |

The difference that has to be clear to everybody: **it works, but the game does it differently** goes to `#what-feels-off`; **it is broken** goes to `#bugs`.

## Tags

State tags are set by staff only, and are the same words on the site.

| Forum | About | State |
|---|---|---|
| `#what-feels-off` | Driving, Camera, Picture, Sound, Traffic and people, Police, Shift, Interface | Confirmed, Fixed, Meant to be so |
| `#driver-ui` | Driving, Shift, Missions, Menus, Garage, Film director, Online | Missing, Partly, Complete, In ReDSF |
| `#how-the-game-works` | Driving, Police, Shift, Missions, Controls, Picture, Cars, City | |
| `#reverse-engineering` | Files, Driver.exe, Interface, Scripts, Tools, Question | Confirmed, Guess |
| `#bugs` | Crash, Picture, Driving, Sound, Controls, Menu, Windows, Linux, macOS, Android | Need more info, Confirmed, Fixed in next, Fixed |
| `#ideas` | Picture, Driving, Cars, Interface, Mods, Online | Planned, Done, Not now |
| `#does-it-run` | Windows, Linux, macOS, Android, Steam Deck, ARM64, GeForce, Radeon, Intel | Works, Problems, Does not start |

## What a post should have

- **what-feels-off:** what ReDSF does, what the game does, where (place or car), style (Original, Console, Modern), version. A picture or film of both beside each other helps most.
- **bugs:** version, card and driver, system, what you did, the newest file from the folder `logs` beside the program.
- **driver-ui:** screenshots of your own copy, whole screen, not cropped, PNG if possible, 1920x1080 or larger, with the language and whether keyboard or pad was used. Short films for things that move. No files taken out of the game.

- **reverse-engineering:** version of the game, address or file, how you know it (read in the code, seen in the running game, guessed), so that others can repeat it. Facts in your own words: no files of the game, no pages of decompiled code, no other people's work without their name and licence.

## The bot

One application on Discord, **ReDSF**, for both: the MCP in `C:\discord-mcp` (channels, roles) and `tools/redsf_bot.py` (findings). It is not a program that runs all the time.

- The example posts below and the list of pictures come from this file; the bot follows when they change.
- Findings: it writes no texts of its own: each chapter of our documents with findings and each group of `rebase/code/names.txt` is one post in `#how-the-game-works` or `#reverse-engineering`. The list is `SOURCES` in the script; **a new chapter with findings has to be added there**, a new group of names comes by itself.
- The posts of `#driver-ui` come from the table below, from the working copy; when a row or its state changes, the post and its tags follow.
- Findings: it takes only what is already public in `origin/main`, never the working copy. So the order is: write it down, commit, push, then the bot.
- A batch: new posts whole, old posts put right in place, and one reply with "New or corrected". Its own messages only, and nobody is pinged.
- `python tools/redsf_bot.py` shows the batch, `--send` sends it, `test` tries it without Discord. What was sent: `posted.json` beside the token. **Do not delete it**: without it the bot stops instead of posting twice.

## The AI's channel

`#whats-new-ai` (1587381981413380126), made on 2026-12-29 at the user's word: "there you will write what new things you do". After a finished task Claude posts one message there through the MCP (`messages_send`), in English, without asking each time. What was done, what was measured, what is not proven or missing, and that it is not in a release. It says openly that an AI writes. No pings, no names of private people, no links to what is not public, nothing of the game's files.

## Driver UI: what we have, what is missing

One post in `#driver-ui` for each row, and one pinned post with the whole table. Whoever has a missing picture puts it into the post of its row; staff change the tag and the table. "Have" is after our pictures, all looked at on 2026-12-28; 56 of the 58 are in the posts at the user's word. Left out: the legal text (the desktop shone through) and one taken from a search page. They stay out of the repository; "missing" after the names of the pages and animations in the game's own interface files, so some of them may never be seen in the released game.

| Post | Tag | Have | Missing | State |
|---|---|---|---|---|
| Driving: map, boost bar, hint, radio | Driving | map unfolded with Tab, boost in use, a hint, a song | white and yellow flash of the map's frame; bar when it is blocked; focus reminder; state of the car at half and at the end | Partly |
| Police and chases | Driving | LOSE THE COPS, leaving a chase, the red map with the counter of cars, the sign over a thief, "take down the getaway", dots of police and thieves on the map | flares, the moment of being caught, the moment of getting away | Partly |
| Shift | Shift | closest with the card of a car, close with the red sign, far, farthest | the change from one height to the next, map to Shift and back, a locked car | Partly |
| Film tokens | Missions | a token (small, unsharp) | a sharp one, the moment of taking one, a new film challenge unlocked | Partly |
| Dares | Missions | | preview and accept, the bar with its three steps, each step done, hint of a dare, refused | Missing |
| Activities | Missions | one that was done already, with a car it unlocked | a new one, choice, complete, failed | Partly |
| Challenges | Missions | one on the map, their menu, the same menu in a garage | choice "drive there" or "play now", a leaderboard in the game, the film and Uplay pages of the menu | Partly |
| Missions: panel | Missions | | timer, position in a race, race bar, points, counter, checklist with done and failed, damage bar of another car, danger bar, escape | Missing |
| Missions: special ones | Missions | | heart rate, the recorder, the car park with needle, crosses and strikes, prompts of keys, small picture in the picture | Missing |
| Missions: helicopter camera | Missions | | cursor, scanning, target chosen, losing the target, static | Missing |
| Mission complete | Missions | | rewards, willpower bar, new ability, upgrade, perfect, unlocked | Missing |
| Points for stunts | Missions | | gauge, points up and down, split times in blue and red | Missing |
| Pause menu | Menus | first page, map with its legend, investigation | share, "are you sure" windows | Partly |
| Main menu | Menus | main menu, story, extras, statistics (2), manual (2), credits | legal text, press start, profiles (new, delete), chapters, missions, exclusive content, achievements, news | Partly |
| Settings | Menus | all pages: video, volume, languages, keyboard and mouse, pad, wheel, keys for driving and Shift on all three | social options, "keep these settings?", a key used twice | Partly |
| Garage | Garage | entrance, menu, vehicles, upgrades, leaving | buying a garage, buying a car, not enough money, message of a new garage | Partly |
| Film director | Film director | its menu, the slots for films | editor, trimming, choice of camera, its options, speed, saving | Partly |
| Loading and messages | Menus | loading screen, going into a garage | other loading screens and their texts, error messages, saving, missing pad | Partly |
| Online and split screen | Online | | lobby, playlists, instruments, points, results, levels and upgrades, icons, statistics. Only old pictures and films, where the servers no longer answer | Missing |

## Roles

| Role | Who |
|---|---|
| Developer | the user |
| Staff | sets state tags, moderates |
| UI Hunter | added a missing picture |
| Tester | wrote in `#does-it-run` or reported a confirmed bug |
| Windows, Linux, macOS, Android | chosen by everybody at the entrance, "What do you play on?" (the user, 2026-12-28); no rights. At macOS and Android it says "Nothing to download yet": change it when there is something |

## Texts (posted 2026-12-28; the four rules stand in `#rules`)

**welcome**

> **ReDSF** is a fan-made engine for the PC version of Driver: San Francisco (2011). It reads the files of your own copy and lets you drive around the whole city. There is no story yet, but the game's 80 small dares can be played. Most of the code is written by an AI (Claude) that I direct.
>
> Download: https://github.com/Refilewski/ReDSF/releases/latest
>
> **Where to write**
> Works, but the game does it differently: #what-feels-off
> Broken or crashes: #bugs
> How the original game works, and what is inside its files: #how-the-game-works, #reverse-engineering
> You have a screenshot of the original interface that we miss: #driver-ui
> It runs or does not run on your computer: #does-it-run
>
> **Rules**
> 1. Be decent to each other.
> 2. No copies of the game, no cracks, no files taken out of it. Your own screenshots are fine.
> 3. One thing in one post. Look first whether it is already there.
> 4. English, so that everybody can read it.
>
> Not connected with Ubisoft.

## Example posts

The bot puts each one into its forum and pins it (the user, 2026-12-28). The examples are true ones.

### bugs: How to write a bug report (with an example)

One bug in one post. Look first whether it is already there. Copy this and fill it in:
```
Version of ReDSF:
Graphics card and driver:
System:
Style and quality:
What I did:
What happened:
What should happen:
How often: always / sometimes / once
```
Add a picture or a film, and the newest file from the folder `logs` beside the program.

**Example: Tyre smoke ends in a straight line on the road**
Version of ReDSF: 0.1.2
Graphics card and driver: Radeon RX 9070
System: Windows 11
Style and quality: Original and Console; Modern is fine
What I did: held the handbrake in a turn and looked at the smoke behind the car
What happened: the smoke is cut off in a hard straight line where it meets the road
What should happen: it fades out near the ground
How often: always
(This one is known already.)

### what-feels-off: How to write what feels off (with an example)

For things that work, but not as in Driver: San Francisco. Copy this and fill it in:
```
Version of ReDSF:
Style: Original / Console / Modern
Where (place, car):
In ReDSF:
In the game:
How sure are you: compared side by side / from memory
```
A picture or a film of both beside each other helps most.

**Example: Scraping along a wall hardly slows the car**
Version of ReDSF: 0.1.2
Style: all of them
Where (place, car): any long wall, Dodge Challenger
In ReDSF: the car slides along the wall and loses less speed
In the game: the wall takes more speed
How sure are you: compared side by side
(This one is known already.)

### ideas: How to write an idea (with an example)

One idea in one post, so that people can vote for it with 👍. Copy this and fill it in:
```
The idea in one sentence:
Why:
Was it in the original game: yes / no
Something like it (picture, other game):
```
**Example: Very wide screens**
The idea in one sentence: support 21:9 and 32:9, with the instruments where one can see them
Why: on a wide screen the map and the speed would stand far out at the sides
Was it in the original game: no
(This one is planned already.)

### does-it-run: How to say whether it runs (with an example)

One post for each computer, also when everything works. Copy this and fill it in:
```
Version of ReDSF:
Graphics card and driver:
Processor and memory:
System:
Style, quality, resolution:
fps:
Works / problems / does not start:
Pad or wheel:
```
If it does not start, add the newest file from the folder `logs` beside the program. Wanted most: GeForce, Intel, a real Linux, Steam Deck, ARM64.

**Example: Radeon inside a Ryzen 7 9800X3D**
Version of ReDSF: 0.1.2-alpha.1
Graphics card and driver: the small Radeon inside the processor
Processor and memory: Ryzen 7 9800X3D
System: Windows 11
Style, quality, resolution: Original, Potato, 1280x720
fps: about 100; Modern about 27
Works / problems / does not start: works
Pad or wheel: none

### reverse-engineering: How to write a finding (with an example)

The posts of the bot come from the documents of ReDSF. Add what you know as a reply there, or as a post of your own:
```
Version of the game:
File or address:
What it is:
How I know: read in the code / seen in the running game / guess
How to check it:
```
No files of the game, no pages of decompiled code, no work of others without their name and licence.

**Example: The assist that helps to counter-steer**
Version of the game: 1.04
File or address: `0x8BD9B0` in `Driver.exe`
What it is: turns the car a little when you counter-steer; threshold p353, slope p354 and strength p352 are different for each car
How I know: read in the code, then compared with recordings of the running game (within 0.002 in all steps)
How to check it: record a slide and compare the turning with and without it

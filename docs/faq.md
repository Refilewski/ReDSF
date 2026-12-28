# Questions people ask about ReDSF

From the questions under the user's post on Reddit and the user's own answers there (2026-12-28), brought up to date for 0.1.2 r1. No names of the people who asked. The bot puts each question into `#faq` on Discord as one message and corrects it when this file changes (`tools/redsf_bot.py`).

### Do I need the original game?

Yes: your own PC copy, version 1.04. ReDSF reads the city, the cars, the sounds and the music from it. No game files are in the download.

### Does it change my game? Can I still play the original?

It changes nothing. ReDSF is a program of its own that only reads the game's folder, so the original stays playable as before. Keep it installed: ReDSF needs those files.

### Is there a story mode? Will there be one?

There are no missions and no story yet. It is the hard part: the original script of the first mission already runs to its end, but separately and without graphics, and a whole game of cutscenes and mission logic comes after that. Realistically that is years of work, so I do not promise it.

### Was this made with AI?

Most of the code was written by an AI (Claude) that I direct. Without it this would not have been possible for me. What it produces is measured against the running game, and the results, the worst ones too, are in the README: https://github.com/Refilewski/ReDSF#-how-close-original-is

### What computer do I need?

A newer graphics card than the original: Vulkan 1.3 with an up-to-date driver and about 2 GB of memory, on paper from GeForce GTX 900 or Radeon RX 400 on. The Modern look also needs ray tracing. Windows 10 or 11 in 64 bits, or Linux. It was measured only on a Radeon RX 9070 and the small Radeon inside a Ryzen; the rest is an estimate. The whole table: https://github.com/Refilewski/ReDSF#-download-and-start

### Does it run on NVIDIA or Intel cards?

It should, because it asks for nothing that belongs to one maker, but I have only AMD cards and have not seen it. If you try it, please say how it went in the forum does-it-run, also when everything works.

### Do I need a processor with AVX2?

No, any 64-bit processor should start it. It was not tried on an old one, so how fast it is there is not known. The graphics card matters more.

### Does it work on Linux?

There is a Linux version since 0.1.2, for x64 and ARM64. So far it was tried only in Debian under WSL, where the processor draws, never on a real graphics card. White dots on the road were seen there.

### Will there be a macOS version?

There is no download. Since 0.1.2 r1 the source has a renderer for Apple's Metal, written by naymapl and tried with the game on an M1; I have no Mac and cannot check it. Whoever has one can build it from the source for themselves.

### Do the cars drive as in the original?

They are meant to: the engine uses the game's own numbers for each car and was compared with the running game. In 24 drives with the same keys, in two Dodge Challengers and a van, our car was 0.6 m from the original one on the way and 1.5 m at the end (medians). After scraping along a wall it can be up to 10 m.

### Do rain and snow change the grip?

No, on the road they are only something to look at. The original game has no such weather, so there is nothing to compare with. If you want slippery roads as an option, say so in the forum ideas.

### Does ReDSF send anything about me?

Only if you say yes. At the first start it asks, and "Send nothing" is chosen first; you can change it later under Esc, About. You can allow crash reports alone (the log of a start that ended badly, with the version and the system), or also a few numbers after a normal end: version, system, graphics card and driver, style and quality, size of the picture, minutes and fps. Folders, your user name and the name of the computer are taken out of the logs, and there is no number that stands for you or your computer. Details: https://github.com/Refilewski/ReDSF/blob/main/docs/telemetry.md

### Is it only the modern look?

No. **Original** is meant to be the picture of 2011, **Console** brings back the colours and the film grain that the PC version came without, and **Modern** has ray-traced light and other times of day. You can switch between them while driving.

### Can I use cars from Forza, or the DSForza mod?

Not yet. That mod is made for the original game, so its cars do not work here. An importer of our own is planned: it will read the cars from the unpacked files of your own copy of Forza Horizon 2 (Xbox One). There is no date.

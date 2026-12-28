# Questions people ask about ReDSF

From the questions under the user's post on Reddit and the user's own answers there (2026-12-28), brought up to date for 0.1.2. No names of the people who asked. The bot puts each question into `#faq` on Discord as one message and corrects it when this file changes (`tools/redsf_bot.py`).

### Do I need the original game?

Yes: your own PC copy, version 1.04. ReDSF reads the city, the cars, the sounds and the music from it. No game files are in the download.

### Does it change my game? Can I still play the original?

It changes nothing. ReDSF is a program of its own that only reads the game's folder, so the original stays playable as before. Keep it installed: ReDSF needs those files.

### Is there a story mode? Will there be one?

There are no missions and no story yet. It is the hard part: the original script of the first mission already runs to its end, but separately and without graphics, and a whole game of cutscenes and mission logic comes after that. Realistically that is years of work, so I do not promise it.

### Was this made with AI?

Most of the code was written by an AI (Claude) that I direct. Without it this would not have been possible for me. What it produces is measured against the running game, and the results, the worst ones too, are in the README: https://github.com/Refilewski/ReDSF#how-close-original-is

### What computer do I need?

A newer graphics card than the original: Vulkan 1.3 with an up-to-date driver and about 2 GB of memory, on paper from GeForce GTX 900 or Radeon RX 400 on. The Modern look also needs ray tracing. Windows 10 or 11 in 64 bits, or Linux. It was measured only on a Radeon RX 9070 and the small Radeon inside a Ryzen; the rest is an estimate. The whole table: https://github.com/Refilewski/ReDSF#start

### Does it run on NVIDIA or Intel cards?

It should, because it asks for nothing that belongs to one maker, but I have only AMD cards and have not seen it. If you try it, please say how it went in the forum does-it-run, also when everything works.

### Do I need a processor with AVX2?

No, any 64-bit processor should start it. It was not tried on an old one, so how fast it is there is not known. The graphics card matters more.

### Does it work on Linux?

There is a Linux version since 0.1.2, for x64 and ARM64. So far it was tried only in Debian under WSL, where the processor draws, never on a real graphics card. White dots on the road were seen there.

### Will there be a macOS version?

Not now. The program was built for Apple Silicon and passed the tests that need no game, but nobody has driven with it, so it is not among the downloads. Original should be possible; Modern is the hard part, because ray tracing with Vulkan does not work there yet.

### Do the cars drive as in the original?

They are meant to: the engine uses the game's own numbers for each car and was compared with recordings of the real game. With the same controls in the Dodge Challenger, 7 seconds of throttle, brake and reverse ended 1.6 m from where the original did, and a slalom that scraped a wall 5.1 m. Only the Challenger was compared like that, and scraping along walls still costs less speed than it should.

### Do rain and snow change the grip?

No, on the road they are only something to look at. The original game has no such weather, so there is nothing to compare with. If you want slippery roads as an option, say so in the forum ideas.

### Is it only the modern look?

No. **Original** is meant to be the picture of 2011, **Console** brings back the colours and the film grain that the PC version came without, and **Modern** has ray-traced light and other times of day. You can switch between them while driving.

### Can I use cars from Forza, or the DSForza mod?

Not yet. That mod is made for the original game, so its cars do not work here. An importer of our own is planned: it will read the cars from the unpacked files of your own copy of Forza Horizon 2 (Xbox One). There is no date.

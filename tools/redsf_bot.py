"""The ReDSF bot: puts what we found out about the original game on Discord, in batches (../docs/discord.md, "The bot").

    python tools/redsf_bot.py            shows what a batch would hold; sends nothing
    python tools/redsf_bot.py --full     the same with the whole text
    python tools/redsf_bot.py --send     sends it
    python tools/redsf_bot.py test       tries it against a pretended Discord

There are no notes for the bot alone: it takes the chapters of SOURCES and the groups of rebase/code/names.txt, one post in a forum for each, from what is already public (origin/main). What changed is put right in the old messages, and one reply to the post says what is new.
What was sent stands in posted.json beside the token, in C:/discord-mcp (DSF_BOT_DIR), after every message: a batch that broke off goes on where it stopped.
"""
import argparse, json, os, re, subprocess, sys, time, urllib.error, urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]; HOME = Path(os.environ.get("DSF_BOT_DIR", "C:/discord-mcp")); API = "https://discord.com/api/v10"
WEB = "https://github.com/Refilewski/ReDSF/blob/main/"; LIMIT = 1900  # Discord takes 2000 characters
HOW, CODE, UI = "how-the-game-works", "reverse-engineering", "driver-ui"; FAQ, GET = "faq", "download"; PLAIN = (FAQ, GET); LIST = "The whole list: what we have, what is missing"
SOURCES = [  # forum, tag, document, chapter (as it begins; "A > B": B inside A), name of the post
    (HOW, "Driving", "docs/physics.md", "How the game drives", "How the game drives"),
    (HOW, "Driving", "docs/physics.md", "Measured in the game", "Driving: measured in the game"),
    (HOW, "Police", "docs/WORLD.md", "Police > How the game does it", "Police and chases"),
    (HOW, "Shift", "docs/WORLD.md", "Shift > How the game does it", "Shift"),
    (HOW, "Driving", "docs/WORLD.md", "Read in the program", "Traffic lights, queues, sound of places and the horn"),
    (HOW, "Controls", "docs/CONTROLS.md", "The original's assignments", "Keys, pads and wheels of the original"),
    (HOW, "Picture", "docs/physics.md", "Picture effects", "Picture effects"),
    (HOW, "Picture", "docs/FORMATS.md", "Skies, moods and distance", "Skies, moods and how far you see"),
    (HOW, "Missions", "docs/missions.md", "Findings", "Missions: what their scripts show"),
    (CODE, "Files", "docs/FORMATS.md", "Game and files", "Where to find what in the game's folder"),
    (CODE, "Files", "docs/FORMATS.md", "Cars", "Cars: dngvehicles.sp"),
    (CODE, "Files", "docs/FORMATS.md", "City", "The city: san_francisco.dngc"),
    (CODE, "Files", "docs/FORMATS.md", "Collisions", "Collisions"),
    (CODE, "Files", "docs/FORMATS.md", "Effects > How a bit flies", "Effects: how a bit flies"),
    (CODE, "Files", "docs/FORMATS.md", "Effects > What a thing throws", "What things on the street throw: ASRD"),
    (CODE, "Files", "docs/FORMATS.md", "Props", "Things that fall over"),
    (CODE, "Files", "docs/FORMATS.md", "Scripts", "Scripts: *.fchunk"),
    (CODE, "Files", "docs/FORMATS.md", "The save", "The save: autosave.dat"),
    (CODE, "Files", "docs/FORMATS.md", "Subtitles", "Subtitles"),
    (CODE, "Files", "docs/FORMATS.md", "Another city", "Another city next to the original"),
    (CODE, "Files", "docs/FORMATS.md", "Newer findings by others", "Findings by others"),
    (CODE, "Files", "docs/FORMATS.md", "Sounds", "Sounds"),
    (CODE, "Files", "docs/FORMATS.md", "Roads for traffic", "Roads for traffic"),
    (CODE, "Files", "docs/FORMATS.md", "People", "People"),
    (CODE, "Files", "docs/FORMATS.md", "Animations", "Animations (AGRA)"),
    (CODE, "Files", "docs/FORMATS.md", "Cutscenes", "Cutscenes: cutscenes.sp"),
    (CODE, "Interface", "docs/FORMATS.md", "Interface", "The interface: GUI_*.fchunk"),
    (CODE, "Interface", "docs/FORMATS.md", "Signs of a film token", "Signs of a film token"),
    (CODE, "Interface", "docs/FORMATS.md", "Streets of the minimap", "Streets of the minimap"),
    (CODE, "Files", "docs/FORMATS.md", "Water", "Water"),
    (CODE, "Driver.exe", "docs/physics.md", "Memory of the game", "Memory: car, wheels, controls"),
]
NAMES = "rebase/code/names.txt"


def public(path):
    r = subprocess.run(["git", "show", f"origin/main:{path}"], cwd=ROOT, capture_output=True)
    if r.returncode: sys.exit(f"{path} is not in origin/main")
    return r.stdout.decode("utf8").replace("\r", "")


def chapter(text, path):
    """The lines below a heading, up to the next one of the same rank"""
    lines = text.split("\n")
    for name in path.split(" > "):
        at = next((i for i, l in enumerate(lines) if re.match(r"#+ ", l) and l.lstrip("# ").startswith(name)), None)
        if at is None: sys.exit(f"No chapter {path!r}: put SOURCES right in {Path(__file__).name}")
        rank = len(lines[at].split(" ")[0]); end = next((i for i in range(at + 1, len(lines)) if (m := re.match(r"(#+) ", lines[i])) and len(m[1]) <= rank), len(lines)); title = lines[at].lstrip("# "); lines = lines[at + 1:end]
    return title, "\n".join(lines).strip()


def inside(line):
    """Lines for whoever works in this repository, not for readers; a line that names a licence always stays"""
    return re.match(r"\s*- \*\*(To be made|Missing)", line) or "others.py" in line and "(MIT" not in line


def plain(text):
    """Discord shows no tables and no links to our files: a row becomes a point, a link keeps its words"""
    out, head = [], None
    for l in re.sub(r"\[([^\]]+)\]\((?!https?:)[^)]*\)", r"\1", text).split("\n"):
        if inside(l): continue
        if l.lstrip().startswith("|"):
            cells = [c.strip().replace("\\|", "|") for c in re.split(r"(?<!\\)\|", l.strip().strip("|"))]
            if all(re.fullmatch(r":?-+:?", c) for c in cells): continue
            if head is None: head = cells; continue
            rest = "; ".join(f"{h}: {c}" if h and len(cells) > 2 else c for h, c in zip(head[1:], cells[1:]) if c); out.append(f"- **{cells[0].strip('*')}**" + (f": {rest}" if rest else "")); continue
        head = None; out.append(re.sub(r"^#{3,} ", "### ", l))
    return re.sub(r"\n{3,}", "\n\n", "\n".join(out)).strip()


def groups(text):
    """names.txt: every remark that begins a group, with the names below it"""
    found = []
    for block in re.split(r"\n\s*\n", text)[1:]:  # the first block says how the file is written
        lines = block.strip().split("\n"); about = " ".join(l.lstrip("# ") for l in lines if l.startswith("#")); names = []
        for l in lines:
            if l.startswith("#") or not l.strip(): continue
            what, _, remark = l.partition(";"); names.append(f"- `{what.strip()}`" + (f": {remark.strip()}" if remark.strip() else ""))
        if about or not found: found.append([about or "The game's main object", names])
        else: found[-1][1] += names
    for about, names in found:
        title = re.split(r"[,:;(]|\.(?:\s|$)", about)[0].strip()[:80]; yield title, f"{about}\n\n" + "\n".join(names)


def posts():
    texts = {}
    for forum, tag, path, name, title in SOURCES:
        real, body = chapter(texts.setdefault(path, public(path)), name); anchor = re.sub(r"[^\w\- ]", "", real.lower()).replace(" ", "-")
        if " > " in name: before = texts[path].split("\n"); at = next(i for i, l in enumerate(before) if re.match(r"#+ ", l) and l.lstrip("# ").startswith(name.split(" > ")[0])); n = sum(l.lstrip("# ") == real for l in before[:at] if l.startswith("#")); anchor += f"-{n}" * (n > 0)  # GitHub numbers headings with the same words
        yield forum, tag, title, f"{plain(body)}\n\nSource: <{WEB}{path}#{anchor}>"
    for title, body in groups(public(NAMES)): yield CODE, "Driver.exe", f"Driver.exe: {title}", f"{body}\n\nAddresses are those of version 1.04; a name with ? is a guess. Source: <{WEB}{NAMES}>"


def pieces(text):
    """Messages that Discord takes: broken between lines, a very long line between sentences or words"""
    out = [""]
    for line in text.split("\n"):
        while len(line) > LIMIT:
            cut = max(line.rfind(". ", 0, LIMIT) + 1, 0) or max(line.rfind(" ", 0, LIMIT), 0) or LIMIT; out += [line[:cut], ""]; line = line[cut:].lstrip()
        if len(out[-1]) + len(line) + 1 > LIMIT: out.append("")
        out[-1] += ("\n" if out[-1] else "") + line
    return [p.strip() for p in out if p.strip()]


def pictures():
    """#driver-ui: the table of docs/discord.md, a post for each row and one with all of them. Our own list, so the working copy will do"""
    _, body = chapter((ROOT / "docs/discord.md").read_text("utf8"), "Driver UI"); rows = [[c.strip() for c in l.strip().strip("|").split("|")] for l in body.split("\n") if l.startswith("|")][2:]
    yield UI, [], LIST, "Pictures of the original game's interface, so that ReDSF can look the same. Each row has a post of its own: put a missing picture there.\n\n" + "\n".join(f"- **{r[0]}** ({r[4].lower()}): {r[3]}" for r in rows) + "\n\nThe names of what is missing come from the game's own interface files, so some of it may never be seen in the released game."
    for name, tag, have, missing, state in rows:
        yield UI, [tag, state], name, f"**We have:** {have or 'nothing yet'}\n**Missing:** {missing}\n\nHave you got one of these? Put it here: a screenshot from your own copy, the whole screen, PNG if possible, 1920x1080 or larger. Say whether you use keyboard or pad, and the language. Short films for things that move. No files taken out of the game."


def examples():
    """The pinned post of each forum that says how to write there: "Example posts" of docs/discord.md"""
    _, body = chapter((ROOT / "docs/discord.md").read_text("utf8"), "Example posts")
    for part in re.split(r"(?m)^### ", body)[1:]: head, _, text = part.partition("\n"); forum, title = head.split(": ", 1); yield forum, [], title, text.strip()


def questions():
    """#faq, an ordinary channel: every question of docs/faq.md is one message"""
    for part in re.split(r"(?m)^### ", (ROOT / "docs/faq.md").read_text("utf8").replace("\r", ""))[1:]: ask, _, text = part.partition("\n"); yield FAQ, [], ask.strip(), f"**{ask.strip()}**\n{text.strip()}"


TRIED = {"windows-x64.zip": ("Windows x64", "for most people; tried on Radeon cards"), "windows-arm64.zip": ("Windows ARM64", "nobody has driven with it yet", "0.1.7"), "linux-x64.tar.gz": ("Linux x64", "0.1.8 ran on an RTX 3050 laptop, 0.1.9 was not tested"), "linux-arm64.tar.gz": ("Linux ARM64", "nobody has driven with it yet", "0.1.6")}  # as in README.md, "Start"; last: the release with the newest file, when the latest one has none


def download(release):
    """#download, one message that follows the latest release on GitHub"""
    files = []
    for end, (system, tried, *older) in TRIED.items():
        if a := next((a for a in release["assets"] if a["name"].endswith(end)), None): files.append(f"- **[{system}]({a['browser_download_url']})** ({a['size'] / 1e6:.0f} MB): {tried}")
        elif older: files.append(f"- {system}: no new file, the last one is in [{older[0]}](<https://github.com/Refilewski/ReDSF/releases/tag/v{older[0]}>); {tried}")
    if len(files) != len(TRIED): sys.exit("The latest release has not all the files that TRIED names")
    yield GET, [], "Download", f"# {release['name']}\n" + "\n".join(files) + f"""

**You need your own PC copy of Driver: San Francisco (1.04).** Nothing of the game is in these files, and ReDSF only reads it.
1. Unpack all files into a folder of their own and start ReDSF.
2. If it does not find the game by itself, choose the folder with `Driver.exe`.
3. Enter: drive. Esc: menu, which also lists all keys.

It needs a graphics card with Vulkan 1.2 or newer and a new driver; the Modern look also needs ray tracing. The program is not signed, so Windows may warn about it.

What is new and what does not work: <{release['html_url']}>
Take it only from GitHub: <https://github.com/Refilewski/ReDSF/releases>"""


def latest():
    with urllib.request.urlopen(urllib.request.Request("https://api.github.com/repos/Refilewski/ReDSF/releases/latest", headers={"User-Agent": "release-reader"}), timeout=30) as r: return json.loads(r.read())


class Discord:
    def __init__(self):
        env = dict(l.split("=", 1) for l in (HOME / ".env").read_text("utf8").splitlines() if "=" in l and not l.startswith("#")); self.guild = env.get("DISCORD_DEFAULT_GUILD_ID", "").strip(); self.token = "Bot " + env.get("DISCORD_TOKEN", "").strip().removeprefix("Bot").strip()
        if len(self.token) < 50 or not self.guild: sys.exit(f"No token or no server in {HOME / '.env'}: the user writes the token there")
    def __call__(self, how, path, body=None):
        for _ in range(8):
            q = urllib.request.Request(API + path, None if body is None else json.dumps(body).encode(), {"Authorization": self.token, "Content-Type": "application/json", "User-Agent": "DiscordBot (custom, 1.0)"}, method=how)
            try:
                with urllib.request.urlopen(q, timeout=30) as r: data = r.read(); return json.loads(data) if data else None
            except urllib.error.HTTPError as e:
                said = e.read().decode("utf8", "replace")
                if e.code != 429: sys.exit(f"Discord refused {how} {path}: {e.code} {said[:300]}")
                wait = float(json.loads(said).get("retry_after", 5)) + .2
                if wait > 120: sys.exit(f"Discord wants {wait / 60:.0f} minutes of rest: start --send again after that, it goes on where it stopped")
                time.sleep(wait)
        sys.exit("Discord says all the time that we are too fast")


def message(text): return {"content": text, "flags": 4, "allowed_mentions": {"parse": []}}  # 4: no preview of links; nobody is called by a text


def send(d, wanted, state, keep):
    """state: forum/name of a post -> its thread, messages and what they say; keep() writes it down"""
    channels = {c["name"]: c for c in d("GET", f"/guilds/{d.guild}/channels") if c["type"] == 15 or c["name"] in PLAIN}; there = {(t["parent_id"], t["name"]) for t in d("GET", f"/guilds/{d.guild}/threads/active")["threads"]}
    for f in {w[0] for w in wanted} - channels.keys(): sys.exit(f"There is no channel #{f} on the server: docs/discord.md")
    for forum, tag, title, text in wanted:
        want = pieces(text); key = f"{forum}/{title}"; s = state.get(key)
        tags = [tag] if isinstance(tag, str) else tag
        if s and s["said"] == want and s["told"] == text and s["tags"] == tags: continue
        ids = [t["id"] for t in channels[forum].get("available_tags", []) if t["name"] in tags]
        if not s and forum in PLAIN: m = d("POST", f"/channels/{channels[forum]['id']}/messages", message(want[0])); s = state[key] = {"thread": channels[forum]["id"], "messages": [m["id"]], "said": want[:1], "told": text, "tags": tags}; keep()
        elif not s:
            if (channels[forum]["id"], title) in there: sys.exit(f"The post {title!r} is there, but posted.json does not know it: nothing more is sent, so that nothing stands there twice")
            t = d("POST", f"/channels/{channels[forum]['id']}/threads", {"name": title, "applied_tags": ids, "message": message(want[0])})
            s = state[key] = {"thread": t["id"], "messages": [t["id"]], "said": want[:1], "told": text, "tags": tags}; keep()
            if title == LIST or title.startswith("How to "): d("PATCH", f"/channels/{t['id']}", {"flags": 2})  # the first message of a post in a forum has the number of the post
        elif forum not in PLAIN: d("PATCH", f"/channels/{s['thread']}", {"archived": False} | ({"applied_tags": ids} if s["tags"] != tags else {})); s["tags"] = tags
        at = f"/channels/{s['thread']}/messages"
        for i, w in enumerate(want):
            if i < len(s["said"]):
                if s["said"][i] != w: d("PATCH", f"{at}/{s['messages'][i]}", message(w)); s["said"][i] = w; keep()
            else: s["messages"].append(d("POST", at, message(w))["id"]); s["said"].append(w); keep()
        while len(s["said"]) > len(want): d("DELETE", f"{at}/{s['messages'][-1]}"); s["messages"].pop(); s["said"].pop(); keep()
        if s["told"] != text:
            if forum in (HOW, CODE) and tag and (new := fresh(s["told"], text)):
                for p in pieces("**New or corrected**\n" + "\n".join(new)): d("POST", at, message(p))
            s["told"] = text; keep()
        print(f"sent  #{forum}  {title}", flush=True)


def fresh(old, new):
    """Lines that say something new; a document that only moved to another folder is not news"""
    same = lambda l: re.sub(r"[\w./-]*/([\w-]+\.md)", r"\1", l); old = {same(l) for l in old.split("\n")}
    return [l for l in new.split("\n") if l.strip() and not l.startswith("Source: <") and same(l) not in old]


def test():
    class Pretended:
        guild = "1"
        def __init__(self): self.n = 100; self.posts = {}; self.calls = 0; self.stop = None
        def __call__(self, how, path, body=None):
            self.calls += 1
            if self.stop is not None and self.calls > self.stop: raise ConnectionError
            p = path.strip("/").split("/")
            if p[-1] == "channels": return [{"id": f, "name": f, "type": 15, "available_tags": []} for f in (HOW, CODE, UI, "bugs", "ideas", "what-feels-off", "does-it-run")]
            if p[-1] == "active": return {"threads": [{"name": v["name"], "parent_id": v["in"]} for v in self.posts.values()]}
            if body and "content" in body.get("message", body): assert 0 < len(body.get("message", body)["content"]) <= 2000 and body.get("message", body)["allowed_mentions"] == {"parse": []}
            self.n += 1; n = str(self.n)
            if p[-1] == "threads": assert len(body["name"]) <= 100; self.posts[n] = {"in": p[1], "name": body["name"], "m": {n: body["message"]["content"]}}
            elif how == "POST": self.posts[p[1]]["m"][n] = body["content"]
            elif how == "DELETE": del self.posts[p[1]]["m"][p[3]]
            elif p[-2] == "messages": self.posts[p[1]]["m"][p[3]] = body["content"]
            return {"id": n}
    said = lambda d: {v["in"] + "/" + v["name"]: list(v["m"].values()) for v in d.posts.values()}; real = [*posts(), *pictures(), *examples()]; titles = [p[0] + "/" + p[2] for p in real]
    assert len(real) > 30 and len(set(titles)) == len(titles), "two posts with one name"
    assert all(len(p[3]) > 150 for p in real), [p[2] for p in real if len(p[3]) <= 150]
    squeeze = lambda t: re.sub(r"\s", "", t); assert all(squeeze("".join(pieces(p[3]))) == squeeze(p[3]) for p in real), "a text lost something when it was cut"
    d, state = Pretended(), {}; send(d, real, state, lambda: None); assert said(d) == {p[0] + "/" + p[2]: pieces(p[3]) for p in real}
    before = d.calls; send(d, real, state, lambda: None); assert d.calls == before + 2, "nothing changed, but something was sent"
    a = [(HOW, "T", "x", "one\n" + "long " * 900 + "\nend")]; b = [(HOW, "T", "x", "one\ntwo")]; d, state = Pretended(), {}; send(d, a, state, lambda: None); x = HOW + "/x"; assert len(said(d)[x]) == 4
    send(d, b, state, lambda: None); assert said(d)[x] == ["one\ntwo", "**New or corrected**\ntwo"], said(d)
    whole = Pretended(); send(whole, real[:6], {}, lambda: None)
    for stop in range(2, whole.calls):  # breaks off after any message, then goes on
        d, state = Pretended(), {}; d.stop = stop
        try: send(d, real[:6], state, lambda: None)
        except ConnectionError: pass
        d.stop = None; send(d, real[:6], state, lambda: None); assert said(d) == said(whole), stop
    class Channel(Pretended):  # #faq: messages in a channel, no posts
        def __init__(self): super().__init__(); self.posts["faq"] = {"in": "", "name": "", "m": {}}
        def __call__(self, how, path, body=None): return [{"id": "faq", "name": "faq", "type": 0}] if path.endswith("/channels") else super().__call__(how, path, body)
    made = {"name": "ReDSF 9.9", "html_url": "https://x", "assets": [{"name": "ReDSF-9.9-" + e, "size": 4e7, "browser_download_url": "https://github.com/Refilewski/ReDSF/releases/download/v9.9.9-alpha.99/ReDSF-9.9.9-alpha.99-" + e} for e in TRIED]}; (_, _, _, text), = download(made); assert len(pieces(text)) == 1 and text.count("](https://") == 4
    q = list(questions()); assert len(q) > 9 and all(len(pieces(t)) == 1 for *_, t in q); d, state = Channel(), {}; send(d, q, state, lambda: None); assert list(d.posts["faq"]["m"].values()) == [t for *_, t in q]
    n = len(d.posts["faq"]["m"]); q[0] = (*q[0][:3], "**changed**"); send(d, q, state, lambda: None); assert len(d.posts["faq"]["m"]) == n and "**changed**" in d.posts["faq"]["m"].values()
    print(f"good: {len(real)} posts, {sum(len(pieces(p[3])) for p in real)} messages")


def main():
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter); a.add_argument("what", nargs="?", choices=["test"]); a.add_argument("--send", action="store_true"); a.add_argument("--full", action="store_true"); a = a.parse_args(); sys.stdout.reconfigure(encoding="utf-8")
    if a.what: return test()
    subprocess.run(["git", "fetch", "-q", "origin", "main"], cwd=ROOT); wanted = [*download(latest()), *questions(), *examples(), *pictures(), *posts()]; file = HOME / "posted.json"; state = json.loads(file.read_text("utf8")) if file.is_file() else {}
    for forum, tag, title, text in wanted:
        s = state.get(f"{forum}/{title}")
        if s and s["told"] == text and s["said"] == pieces(text) and s["tags"] == ([tag] if isinstance(tag, str) else tag): continue
        print(f"{'new    ' if not s else 'changed'} #{forum}  [{tag}] {title}: {len(pieces(text))} messages" if not s else f"changed #{forum}  {title}: {len(fresh(s['told'], text))} new lines")
        if a.full: print("\n".join("    " + l for l in (text.split("\n") if not s else fresh(s["told"], text))))
    for t in state.keys() - {f"{w[0]}/{w[2]}" for w in wanted}: print(f"left   {t}: no longer in our documents; the post stays, look at it by hand")
    if a.send:
        def keep(): new = file.with_suffix(".new"); new.write_text(json.dumps(state, ensure_ascii=False, indent=1), "utf8"); new.replace(file)
        send(Discord(), wanted, state, keep)


if __name__ == "__main__": main()

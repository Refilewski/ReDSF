"""Draws the header, the cards and the footer of README.md into docs/readme: python docs/readme.py

The numbers on the cards come from rebase/compare/measured.json, so after a new measurement (python rebase/compare/measure.py) run this again. Style of the author's profile page, colours of our logo.
"""
import base64, io, json, statistics
from pathlib import Path

from PIL import Image

HERE = Path(__file__).parent; OUT = HERE / "readme"; MEASURED = json.loads((HERE.parent / "rebase/compare/measured.json").read_text("utf-8"))
SANS, MONO = "'Segoe UI', Inter, -apple-system, 'Helvetica Neue', Arial, sans-serif", "'JetBrains Mono', 'Cascadia Code', Consolas, 'SF Mono', Menlo, monospace"
GOLD, ORANGE, TEAL, PALE, GREY = "#FFC928", "#F08A1D", "#3FA7B5", "#E9EEF3", "#93A1AF"


def safe(t): return t.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")
def text(x, y, t, size, fill=PALE, font=SANS, weight=400, more=""): return f'<text x="{x}" y="{y}" fill="{fill}" font-family="{font}" font-size="{size}" font-weight="{weight}" {more}>{safe(t)}</text>'
def picture(file, width):
    b = io.BytesIO(); p = Image.open(HERE / file).convert("RGBA"); p.resize((width, round(width * p.height / p.width)), Image.LANCZOS).save(b, "PNG", optimize=True); return "data:image/png;base64," + base64.b64encode(b.getvalue()).decode()


def frame(id, w, h, accent, body, round_=22):
    """A dark card with a fine grid, a glow in the corner and a light edge on top"""
    return f'''<svg width="{w}" height="{h}" viewBox="0 0 {w} {h}" fill="none" xmlns="http://www.w3.org/2000/svg">
<defs>
<linearGradient id="{id}b" x1="0" y1="0" x2="{w}" y2="{h}" gradientUnits="userSpaceOnUse"><stop stop-color="#0C1A21"/><stop offset="1" stop-color="#0A0D12"/></linearGradient>
<radialGradient id="{id}g" cx="0" cy="0" r="1" gradientUnits="userSpaceOnUse" gradientTransform="translate({w - 40} -10) rotate(140) scale({w * .75:.0f} {h * 1.1:.0f})"><stop stop-color="{accent}" stop-opacity=".30"/><stop offset="1" stop-color="{accent}" stop-opacity="0"/></radialGradient>
<linearGradient id="{id}e" x1="0" y1="0" x2="{w}" y2="0" gradientUnits="userSpaceOnUse"><stop stop-color="{accent}" stop-opacity="0"/><stop offset=".5" stop-color="{accent}"/><stop offset="1" stop-color="{accent}" stop-opacity="0"/></linearGradient>
<pattern id="{id}p" width="44" height="44" patternUnits="userSpaceOnUse"><path d="M44 0H0V44" stroke="#FFFFFF" stroke-opacity=".035"/></pattern>
<clipPath id="{id}c"><rect width="{w}" height="{h}" rx="{round_}"/></clipPath>
</defs>
<g clip-path="url(#{id}c)"><rect width="{w}" height="{h}" fill="url(#{id}b)"/><rect width="{w}" height="{h}" fill="url(#{id}p)"/><rect width="{w}" height="{h}" fill="url(#{id}g)"/>
<rect width="{w}" height="2" fill="url(#{id}e)"><animate attributeName="opacity" values=".5;1;.5" dur="4s" repeatCount="indefinite"/></rect>
{body}
</g><rect x=".75" y=".75" width="{w - 1.5}" height="{h - 1.5}" rx="{round_ - .75}" stroke="#FFFFFF" stroke-opacity=".10" stroke-width="1.5"/></svg>
'''


def header():
    lines = ["the whole city and all 150 cars", "the original look and a new one", "measured against the running game", "no missions yet"]; n = len(lines); turn = ""
    for i, l in enumerate(lines):  # one after another; without animation the first one stays
        a, b = i / n, (i + 1) / n; keys = f"0;{a:.4f};{a + .03:.4f};{b - .03:.4f};{b:.4f};1"
        turn += f'<g opacity="{0 if i else 1}"><animate attributeName="opacity" values="0;0;1;1;0;0" keyTimes="{keys}" dur="14s" repeatCount="indefinite"/>' + text(600, 312, l, 27, GOLD, weight=700, more='text-anchor="middle"') + "</g>"
    dot = f'<circle cx="1010" cy="45" r="5" fill="{GOLD}"/><circle cx="1010" cy="45" r="5" stroke="{GOLD}" stroke-width="2"><animate attributeName="r" values="5;13" dur="2s" repeatCount="indefinite"/><animate attributeName="stroke-opacity" values=".9;0" dur="2s" repeatCount="indefinite"/></circle>'
    return frame("h", 1200, 390, ORANGE, f'''<defs><radialGradient id="hb"><stop stop-color="{TEAL}" stop-opacity=".30"/><stop offset="1" stop-color="{TEAL}" stop-opacity="0"/></radialGradient></defs><circle cx="180" cy="360" r="330" fill="url(#hb)"/>
<image href="{picture("icon.png", 112)}" x="32" y="20" width="50" height="50"/>{text(96, 51, "~/redsf", 16, GREY, MONO)}{dot}{text(1027, 50, "in development", 14, GREY, MONO)}
<image href="{picture("logo-long.png", 1180)}" x="305" y="52" width="590"/>
{text(600, 270, "A new engine for the files of Driver: San Francisco, in Rust and Vulkan", 21, PALE, weight=600, more='text-anchor="middle"')}
{turn}<rect x="470" y="334" width="260" height="1.5" fill="url(#he)"/>{text(600, 364, "$ reads the game you own, holds no files of it", 14, GREY, MONO, more='text-anchor="middle"')}''', 26)


def numbers():
    m = lambda part, k="error": [v[k] for v in MEASURED[part].values()]; ends = sorted(r["apart, median"] for v in MEASURED["drives"].values() for r in v["runs"]); last = [r["apart at the end"] for v in MEASURED["drives"].values() for r in v["runs"]]
    four = [(f"{statistics.median(m('places')) * 100:.1f} %", "between the pictures", f"mean difference, {len(m('places'))} places, median"), (f"{statistics.median(ends):.1f} m", "apart while driving", f"median of {len(ends)} drives; at the end {statistics.median(last):.1f} m"),
            *[(MEASURED["more"][k][0], *MEASURED["more"][k][1:3]) for k in ("camera", "ground")]]
    body = text(40, 50, "ORIGINAL AGAINST THE RUNNING GAME", 15, GOLD, MONO, 700, 'letter-spacing="2"') + text(1160, 50, f"measured {MEASURED['places on']}", 14, GREY, MONO, more='text-anchor="end"')
    for i, (big, what, how) in enumerate(four): x = 40 + i * 288; body += text(x, 128, big, 46, PALE, weight=800) + text(x, 160, what, 18, GOLD, weight=600) + text(x, 184, how, 13, GREY)
    return frame("n", 1200, 216, TEAL, body)


def card(id, title, sign, accent, lines):
    body = text(36, 60, title, 30, PALE, weight=800) + text(554, 58, sign, 14, accent, MONO, 700, 'text-anchor="end"')
    for i, l in enumerate(lines): y = 104 + i * 31; body += f'<rect x="38" y="{y - 11}" width="10" height="10" rx="3" {"fill" if id == "d" else "stroke"}="{accent}" {"" if id == "d" else "stroke-width=\"1.6\""}/>' + text(62, y, l, 17, "#CBD5DF")
    return frame(id, 590, 330, accent, body)


def footer(): return frame("f", 1200, 74, GOLD, f'<image href="{picture("icon.png", 88)}" x="24" y="16" width="42" height="42"/>' + text(82, 43, "ReDSF", 17, PALE, weight=700) + text(1168, 43, "a fan project, not connected with Ubisoft", 14, GREY, MONO, more='text-anchor="end"'), 18)


if __name__ == "__main__":
    OUT.mkdir(exist_ok=True)
    made = {"header": header(), "numbers": numbers(), "footer": footer(),
            "done": card("d", "Done from the real game", "DONE.md", GOLD, ["the city, its light and all 19 moods", "150 cars, their driving, boost and ram", "damage, things that break on the street", "cameras of the car and of Shift", "traffic, people and police, partly ours", "instruments and small map, 76 songs", "130 film tokens, 10 garages, money for driving"]),
            "todo": card("t", "Still to do from the real game", "TODO.md", TEAL, ["65 missions and tutorials, the cutscenes", "36 challenges, 50 activities, 80 dares", "how the original's drivers think", "main menu, pause menu, the large map", "barricades and helicopter of the police", "upgrades in the garages", "split screen and online"])}
    for n, s in made.items(): (OUT / f"{n}.svg").write_text(s, "utf-8", newline="\n"); print(f"docs/readme/{n}.svg {len(s) // 1024} KB")

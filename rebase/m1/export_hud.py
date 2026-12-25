"""Extracts the HUD pieces and tyre smoke from the game into viewer/hud/ (for local use only): python export_hud.py

Confirmed in the files: speedometer digits, lettering and car plates (media/Fonts.fchunk, FNTD fonts), minimap arrow
(media/GUI_SinglePlayer.fchunk), garages (script garages/data/data.lua), tyre smoke (media/SfxParticles.fchunk, the texture after
the material TemplateFrame4x1burnout). The layout on screen is not decoded (SDFF scene "Master"); hud.js takes it from screenshots.
"""

import io
import json
import re
import struct

import common
from dsfforza.formats import chnk
from dsfforza.formats.vehicle_mesh import child, payload
from dsfforza.game import game_data, gui_assets
from PIL import Image

MEDIA, OUT = common.GAME / "media", common.HERE / "viewer" / "hud"


def dds(data: bytes) -> Image.Image:
    return Image.open(io.BytesIO(data)).convert("RGBA")


def fonts():
    """(name, glyph records, texture) of every font."""
    with (MEDIA / "Fonts.fchunk").open("rb") as f:
        for e in chnk.read_chunk(f, 0).entries:
            if e.tag != "PCKG":
                continue
            fntd = child(child(e, "NONR"), "FNTD")
            tex = next(t for t in child(child(e, "MDXN"), "DRSP").children if t.tag == "TEXC")
            yield fntd.name, gui_assets.read_glyphs(payload(f, fntd)), dds(payload(f, child(tex, "DXTC")))


def textures(name: str):
    """The file and the offsets of all DDS textures in media/<name>.fchunk."""
    data = (MEDIA / f"{name}.fchunk").read_bytes()
    return data, [m.start() for m in re.finditer(rb"DDS \x7c\0\0\0", data)]


LETTERS = "KMPH/INT"


def garages() -> list[list[float]]:
    """x, z of the garages: constants of the compiled script garages/data/data.lua, in order. A value used before is not repeated, hence `z`."""
    data = (MEDIA / "ScriptsLuaScripts.fchunk").read_bytes()
    at, out = data.index(b"FISHERMANS WHARF\0"), []
    end, run, name = data.index(b"willpowerRewards\0", at), [], False
    while at < end:  # first the string we stand in, then typed constants: 0 nil, 1 bool, 3 number, 4 string
        stop = data.index(b"\0", at)
        if run:
            out.append(run)
        name, run, at = data[at:stop].isupper() or data[at:stop] == b"vector", [], stop + 1
        while data[at] in (0, 1, 3):
            if data[at] == 3 and name:
                run.append(struct.unpack_from("<f", data, at + 1)[0])
            at += {0: 1, 1: 2, 3: 5}[data[at]]
        at += 5  # type 4 and the length of the next string
    return [[r[0], r[2] if len(r) > 2 and 0 <= r[1] <= 200 else r[1]] for r in out if len(r) > 1]


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    sheets = list(fonts())
    digits = next(s for s in sheets if set(map(ord, "0123456789")) <= set(s[1]) and s[2].size == (512, 64))
    digits[2].save(OUT / "digits.png")
    plates = next(s for s in sheets if s[0] == gui_assets.VEHICLES_FONT)

    # plates: the game's vehicleStats gives the glyphs of make and model, the names are in Locale
    text = game_data.vehiclestats_text(MEDIA / "ScriptsLuaScripts.fchunk")
    tmp = common.HERE / "out" / "vehiclestats.lua"
    tmp.parent.mkdir(exist_ok=True)
    tmp.write_text(text, encoding="utf-8")
    stats, strings = game_data.read_vehiclestats(tmp), gui_assets.read_strings()
    said = lambda v: strings.get(int(v.split(":")[1]), "") if v and v.startswith("ID:") else ""
    shown = json.loads((common.HERE / "viewer/cars/index.js").read_text(encoding="utf-8").split("window.CARS=")[1].split(";window.LUT")[0])
    cars = {}
    for car in shown:
        s = stats.get(car["id"])
        if not s:
            print("not in vehicleStats:", car)
            continue
        cars[car["id"]] = {"name": f"{said(s.get('ManufacturerName'))} {said(s.get('ModelName'))}".strip()}
        for key, field in (("badge", "Manufacturer"), ("plate", "Model")):
            g = plates[1].get(int(s.get(field, 0)))
            if g and g[3] and g[4]:
                cars[car["id"]][key] = [g[3], g[4], g[5], g[6]]
                plates[2].crop((g[1], g[2], g[1] + g[3], g[2] + g[4])).save(OUT / f"{key}-{car['id']}.png")

    agency = next(s for s in sheets if s[0].startswith("Agency"))
    letters, text, x = {}, Image.new("RGBA", (400, 64)), 0
    for c in LETTERS:  # cut out: x, y, width, height, left margin, top, step to the next letter
        g = agency[1][ord(c)]
        text.paste(agency[2].crop((g[1], g[2], g[1] + g[3], g[2] + g[4])), (x, 0))
        letters[c] = [x, 0, g[3], g[4], g[5], g[6], g[7]]
        x += g[3] + 2
    text.crop((0, 0, x, 64)).save(OUT / "text.png")

    data, at = textures("GUI_SinglePlayer")
    big = [o for o in at if struct.unpack_from("<II", data, o + 12) == (128, 256)]
    size = lambda o: struct.unpack_from("<II", data, o + 12)[::-1]
    pic = lambda o: dds(data[o : o + 128 + size(o)[0] * size(o)[1] * 4])
    pic(big[0]).save(OUT / "arrows.png")

    data, at = textures("SfxParticles")
    o = next(o for o in at if o > data.index(b"TemplateFrame4x1burnout"))
    pic(o).save(OUT / "smoke.png")

    info = {"digits": {chr(c): r[1:9] for c, r in digits[1].items() if chr(c) in "0123456789"}, "text": letters, "garages": garages(), "cars": cars}
    (OUT / "hud.js").write_text("window.HUD=" + json.dumps(info), encoding="utf-8")
    print("HUD:", ", ".join(c["name"] for c in cars.values()))


if __name__ == "__main__":
    main()

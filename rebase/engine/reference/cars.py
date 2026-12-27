"""Cars read with the parsers of driversf-forza (MIT). check_data.py compares the engine with this."""

import paths
from dsfforza.build import handling
from dsfforza.convert import paint
from dsfforza.formats import upvh
from dsfforza.formats.chnk import read_root
from dsfforza.game import car_render as cr


def palettes(spool_id) -> list[dict]:
    with paths.ARCHIVE.open("rb") as f:
        full = upvh.entries_for(f, read_root(f).entries, spool_id, None)[0]
        spss = paint.palette_set(f, full)
        entries = [cr.Paint.entry(paint.spsp_params(f, c)) for c in spss.children] if spss else []
    return [
        {"c2": p.c2, "c3": p.c3, "power": p.power, "bias": p.bias, "refl": p.reflection,
         "reflPower": p.reflection_power, "sheen": p.sheen, "sheenPower": p.sheen_power}
        for p in entries
    ]


handling.read_chunk = lambda stream, *_: read_root(stream)  # the list of blocks is read once, not for each car

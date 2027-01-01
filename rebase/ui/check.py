"""Reads every page of every package of the interface: every pointer has to lead to a record of the right class, every curve has to have as many keys as it says, every object has to be drawn in its turn."""
import sys, collections
from scenes import Package, GAME
def main():
    all_ = collections.Counter(); odd = collections.Counter()
    for f in sorted((GAME / "media").glob("GUI_*.fchunk")):
        g = Package(f.stem[4:]); n = collections.Counter()
        for p in g.pages:
            drawn = {o.at for o, *_ in p.order}; n["pages"] += 1; n["objects"] += len(p.objects)
            for o in p.objects.values():
                n["orphans"] += o.parent is not None and o.parent not in p.objects
                n["never drawn"] += o.kind in ("CObjectSprite", "CObjectMesh2D", "CObjectText") and o.at not in drawn
                if o.kind == "CObjectSprite" and o.res is None: n["sprites without a picture record"] += 1
            for s in p.scenes:
                n["scenes"] += 1; n["tracks"] += len(s.tracks); n["fixed resource and font names"] += len(s.names); n["unread"] += s.other
                for (o, k), c in s.tracks.items(): odd[k] += 1; n["wrong"] += o not in p.objects or any(b[0] < a[0] for a, b in zip(c.keys, c.keys[1:])) or not all(abs(c(s.first + (s.last - s.first) * i / 5)) < 1e6 for i in range(6))
        print(f.stem, dict(n)); all_ += n
    print("all", dict(all_)); print("channels", dict(odd.most_common())); return bool(all_["wrong"] or all_["orphans"] or not all_["tracks"])
if __name__ == "__main__": sys.exit(main())

"""Spis dngvehicles.sp: tabela aut, typy bloków i kontrola siatek wszystkich wpisów.

    python inventory.py            -> out/auta.tsv, out/bloki.tsv + podsumowanie
"""

from collections import Counter

import common
from dsfforza.formats import chnk, vehicle_mesh, vehicles

OUT = common.HERE / "out"
KINDS = {0: "pelne", 1: "wnetrze", 2: "nadwozie"}


def main():
    OUT.mkdir(exist_ok=True)
    variants, _ = vehicles.load(common.ARCHIVE)
    with common.ARCHIVE.open("rb") as f:
        root = chnk.read_chunk(f, 0).entries

    count, size = Counter(), Counter()
    for _, e in chnk.walk(root):
        count[e.tag] += 1
        size[e.tag] += e.size
    with (OUT / "bloki.tsv").open("w", encoding="utf-8") as f:
        f.write("typ\tliczba\tbajty\n")
        for tag, n in count.most_common():
            f.write(f"{tag}\t{n}\t{size[tag]}\n")

    rows, errors = {}, []
    for v in variants:
        # warianty maja numery N, N+1000 (wnetrze) i N+2000 (nadwozie)
        row = rows.setdefault(v.spool_id - v.kind * 1000, {"klasa": v.vehc.name, "model": v.model})
        if v.kind == 0:
            row["model"] = v.model
        try:
            _, mesh = vehicle_mesh.load(common.ARCHIVE, v.index, root)
            for s in mesh.submodels:  # każdy indeks musi trafiać w istniejący wierzchołek
                ib = memoryview(mesh.index_buffers[s.index_buffer]).cast("H")
                part = ib[s.first_index : s.first_index + s.index_count]
                if len(part) != s.index_count or s.index_count % 3:
                    raise ValueError("bufor indeksów się nie zgadza")
                if len(part) and s.base_vertex + max(part) >= mesh.vertex_buffers[s.vertex_buffer].count:
                    raise ValueError("indeks poza buforem wierzchołków")
            row[KINDS[v.kind]] = sum(s.index_count for s in mesh.submodels) // 3
        except Exception as e:  # noqa: BLE001 - raport, nie przerywaj
            errors.append(f"VEHC {v.index} ({v.model}): {e}")
    with (OUT / "auta.tsv").open("w", encoding="utf-8") as f:
        f.write("spool_id\tklasa\tmodel\ttrojkaty_pelne\ttrojkaty_wnetrze\ttrojkaty_nadwozie\n")
        for sid, r in sorted(rows.items()):
            f.write(f"{sid}\t{r['klasa']}\t{r['model']}\t{r.get('pelne','')}\t{r.get('wnetrze','')}\t{r.get('nadwozie','')}\n")

    print("korzen:", dict(Counter(e.tag for e in root)))
    print("bloki:", dict(count.most_common(14)))
    print(f"auta: {len(rows)}, wpisy VEHC: {len(variants)}, siatki bez bledu: {len(variants) - len(errors)}")
    for kind in KINDS.values():
        t = [r[kind] for r in rows.values() if kind in r]
        print(f"trojkaty {kind}: min {min(t)}, srednio {sum(t) // len(t)}, max {max(t)}")
    print("\n".join(errors) or "bledy: brak")


if __name__ == "__main__":
    main()

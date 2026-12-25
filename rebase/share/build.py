"""Składa dist/dsf-remaster.html: cały podgląd w jednym pliku, bez danych z gry.

    python build.py

W środku: strony i skrypty z ../m1/viewer oraz dsf-extract.pyz (extract.py, eksportery i parsery MIT z modules.txt),
którym strona (Pyodide) albo zwykły Python wyciąga dane z własnej kopii gry. Danych z gry strona nie zawiera i tego pilnuje check().
"""

import ast
import base64
import html
import io
import json
import re
import zipfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
VIEWER, DIST = ROOT / "m1" / "viewer", HERE / "dist"
EXPORTERS = ["m1/common.py", "m1/export_car.py", "m1/export_hud.py", "m2/common.py", "m2/export_city.py", "m4/export_collision.py"]
LICENCES = {"driversf-forza": "lib/driversf-forza/LICENSE", "dsf-enhanced (worldlod)": "lib/worldlod/LICENSE"}
LINKS = {"drive.html": "#", "index.html": "#cars", "city.html": "#city"}


def tool() -> bytes:
    out = io.BytesIO()
    with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as z:
        def add(name, data):
            z.writestr(zipfile.ZipInfo(name, (2025, 1, 1, 0, 0, 0)), data, zipfile.ZIP_DEFLATED)
        add("__main__.py", (HERE / "extract.py").read_bytes())
        for f in EXPORTERS + (HERE / "modules.txt").read_text().split() + list(LICENCES.values()):
            add("remaster/" + f, (ROOT / f).read_bytes())
    return out.getvalue()


def parts() -> str:
    out, code = [], {}
    for page in LINKS:
        text = (VIEWER / page).read_text(encoding="utf-8")
        style, body = re.search(r"<style>.*?</style>", text, re.S).group(), re.search(r"<body>(.*)</body>", text, re.S).group(1)
        scripts = re.findall(r'<script src="([^"]+)"></script>', body)
        body = re.sub(r"<script.*?</script>\s*", "", body, flags=re.S)
        for a, b in LINKS.items():
            body = body.replace(f'href="{a}"', f'href="{b}"')
        body = body.replace(", <kbd>N</kbd> record", "").replace('<div id="tape">', '<div id="tape" hidden>')
        code.update({s: (VIEWER / s).read_text(encoding="utf-8") for s in scripts if "/" not in s})
        out.append(f'<template id="page-{page[:-5]}" data-scripts="{" ".join(scripts)}">{style}{body.strip()}</template>')
    for name, text in code.items():
        assert "</script" not in text.lower()
        out.append(f'<script type="text/plain" id="code-{name}">\n{text}</script>')
    return "\n".join(out)


def check(page: str, pyz: bytes) -> None:
    """Nic z gry ani z tego komputera nie może trafić do paczki."""
    names = zipfile.ZipFile(io.BytesIO(pyz)).namelist()
    assert all(n.endswith((".py", "LICENSE")) for n in names), names
    texts = [page] + [zipfile.ZipFile(io.BytesIO(pyz)).read(n).decode("utf-8") for n in names]
    for t in texts:
        assert not re.search(r"""window\.(CARS|LUT|CAR|HUD)\s*=\s*(\[\{|\{"|'[A-Za-z0-9+/]{20})""", t), "dane z gry"
        assert not re.search(r"[A-Z]:[\\/]+Users[\\/]", t), "ścieżka z tego komputera"


if __name__ == "__main__":
    pyz, page = tool(), (HERE / "page.html").read_text(encoding="utf-8")
    licences = "\n\n".join(f"{n}\n\n{(ROOT / f).read_text(encoding='utf-8').strip()}" for n, f in LICENCES.items())
    needed = json.dumps(ast.literal_eval(re.search(r"^NEEDED = (\[.*?\])", (HERE / "extract.py").read_text(encoding="utf-8"), re.S | re.M).group(1)))
    page = page.replace("@@LICENCES@@", html.escape(licences)).replace("@@NEEDED@@", needed).replace(
        "@@PARTS@@", parts() + f'\n<script type="text/plain" id="tool-data">{base64.b64encode(pyz).decode()}</script>')
    check(page, pyz)
    DIST.mkdir(exist_ok=True)
    (DIST / "dsf-remaster.html").write_text(page, encoding="utf-8", newline="\n")
    print(f"dist/dsf-remaster.html: {len(page.encode()) / 1e3:.0f} kB, w tym narzędzie {len(pyz) / 1e3:.0f} kB")

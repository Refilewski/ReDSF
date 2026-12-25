"""Pokazuje, na czym stanął każdy agent workflow post-FX (z ich zapisanych transkryptów).

Uruchom: python tools/postfx-progress.py [liczba_ostatnich_kroków=12]
Czyta tylko pliki; nic nie zmienia. Wynik (ostatnie kroki i ostatni tekst każdego agenta)
wystarcza, żeby dokończyć pracę bez ponownej analizy całego kodu.
"""
import glob, json, os, sys

RUN = r"C:\Users\RefilPC\.claude\projects\C--Users-RefilPC-Desktop-Desktop-Programowanie-driver\ae05a5db-b199-4f6d-bec5-76a8b2d11766\subagents\workflows\wf_312dca51-c6b"
N = int(sys.argv[1]) if len(sys.argv) > 1 else 12

done = {}
jp = os.path.join(RUN, "journal.jsonl")
if os.path.exists(jp):
    for line in open(jp, encoding="utf-8"):
        try:
            o = json.loads(line)
        except ValueError:
            continue
        if o.get("type") == "result":
            done[o.get("agentId", "")] = o.get("result")
print(f"Skonczeni agenci (wynik w journal.jsonl): {len(done)}")

for meta in sorted(glob.glob(os.path.join(RUN, "agent-*.meta.json")), key=os.path.getmtime):
    tr = meta.replace(".meta.json", ".jsonl")
    if not os.path.exists(tr):
        continue
    label = json.load(open(meta, encoding="utf-8")).get("description", "?")
    steps, last_text = [], ""
    for line in open(tr, encoding="utf-8"):
        try:
            o = json.loads(line)
        except ValueError:
            continue
        m = o.get("message", {})
        c = m.get("content")
        if not isinstance(c, list) or m.get("role") != "assistant":
            continue
        for x in c:
            if x.get("type") == "tool_use":
                i = x.get("input", {})
                s = i.get("description") or i.get("file_path") or i.get("command") or i.get("pattern") or ""
                steps.append(f"{x.get('name')}: {str(s)[:150]}".replace("\n", " "))
            elif x.get("type") == "text" and x.get("text", "").strip():
                last_text = x["text"].strip()
    from datetime import datetime
    when = datetime.fromtimestamp(os.path.getmtime(tr)).strftime("%Y-%m-%d %H:%M")
    aid = os.path.basename(tr)[len("agent-"):-len(".jsonl")]
    print(f"\n=== {label}  (agent {aid}, ostatni zapis {when}, krokow {len(steps)}){'  [SKONCZONY]' if aid in done else ''}")
    for s in steps[-N:]:
        print("   ", s)
    print("  ostatni tekst:", last_text[:600].replace("\n", " "))

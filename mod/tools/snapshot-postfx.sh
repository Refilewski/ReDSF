#!/usr/bin/env bash
# Co 10 minut zapisuje niezacommitowana prace z dsf-enhanced do backups/postfx-snapshots/<czas>/:
#   tracked.patch  - git diff wzgledem HEAD (wszystkie zmienione sledzone pliki)
#   untracked/     - kopie nowych plikow (bez folderow build/out/dist)
# Zostawia 12 ostatnich kopii. Konczy sie, gdy workflow wpisze 3 wyniki do journal.jsonl
# (albo po 12 godzinach). Niczego w repo nie zmienia.
# Przywrocenie: cd dsf-enhanced && git apply --3way <snap>/tracked.patch && cp -r <snap>/untracked/. .
WORK="$(cd "$(dirname "$0")/.." && pwd)"
REPO="$WORK/dsf-enhanced"
OUT="$WORK/backups/postfx-snapshots"
JOURNAL="${1:-}"
mkdir -p "$OUT"
end=$(( $(date +%s) + 12*3600 ))
snap() {
  local d="$OUT/$(date +%Y-%m-%d_%H%M%S)"
  mkdir -p "$d/untracked"
  (cd "$REPO" && git diff HEAD --relative > "$d/tracked.patch" && git rev-parse HEAD > "$d/BASE_COMMIT" \
    && git status --short --untracked-files=all . | sed -n 's/^?? //p' \
       | grep -v -E '^(out|dist|build|dlss5/build|dlss5/external)/' > "$d/untracked-list.txt" \
    && while IFS= read -r f; do mkdir -p "$d/untracked/$(dirname "$f")"; cp "$f" "$d/untracked/$f"; done < "$d/untracked-list.txt")
  echo "snapshot $d ($(wc -l < "$d/tracked.patch") linii patcha, $(wc -l < "$d/untracked-list.txt") nowych plikow)"
  ls -1d "$OUT"/*/ | sort | head -n -12 | xargs -r rm -rf
}
while true; do
  snap
  if [ -n "$JOURNAL" ] && [ "$(grep -c '"type":"result"' "$JOURNAL" 2>/dev/null)" -ge 3 ] 2>/dev/null; then echo "workflow done"; snap; break; fi
  [ "$(date +%s)" -ge "$end" ] && break
  sleep 600
done

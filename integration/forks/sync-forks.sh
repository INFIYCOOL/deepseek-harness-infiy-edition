#!/bin/sh
# Materialize the pinned fork sources recorded in manifest.json.
#
# Checkouts land in .work/<id> at the exact commit the manifest names. Nothing
# is written into the repository tree, and no source is built by this script.
set -eu

here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
work="$here/.work"
manifest="$here/manifest.json"
selected="${1:-}"

mkdir -p "$work"

node -e '
const manifest = require(process.argv[1])
for (const source of manifest.sources) {
  if (process.argv[2] && source.id !== process.argv[2]) continue
  process.stdout.write(`${source.id}\t${source.repository}\t${source.head}\n`)
}
' "$manifest" "$selected" | while IFS="$(printf '\t')" read -r id repository head; do
    target="$work/$id"
    if [ -d "$target/.git" ] && [ "$(git -C "$target" rev-parse HEAD)" = "$head" ]; then
        echo "$id: already at $head"
        continue
    fi
    echo "$id: fetching $repository at $head"
    rm -rf "$target"
    mkdir -p "$target"
    git -C "$target" init --quiet
    git -C "$target" remote add origin "https://github.com/$repository.git"
    if ! git -C "$target" fetch --quiet --depth 1 origin "$head"; then
        # Some servers refuse fetch-by-sha; fall back to the full branch.
        git -C "$target" fetch --quiet origin
    fi
    git -C "$target" checkout --quiet --detach "$head"
done

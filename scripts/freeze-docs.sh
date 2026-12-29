#!/usr/bin/env bash
# Freeze website/docs.html (the editable latest) for a release tag.
# Usage: scripts/freeze-docs.sh vX.Y.Z
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

if [[ $# -ne 1 ]]; then
  echo "usage: $0 vX.Y.Z" >&2
  exit 2
fi
TAG="$1"
if [[ ! "$TAG" =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
  echo "invalid version tag: $TAG (expected vX.Y.Z)" >&2
  exit 2
fi

SOURCE="website/docs.html"
SNAPSHOT="website/docs/$TAG.html"
VERSIONS="website/docs/versions.json"
for required in "$SOURCE" "$VERSIONS"; do
  if [[ ! -f "$required" ]]; then
    echo "missing $required" >&2
    exit 1
  fi
done
if [[ -e "$SNAPSHOT" ]]; then
  echo "refusing to overwrite existing freeze: $SNAPSHOT" >&2
  exit 1
fi

# Both outputs are computed before either file is written.
python3 - "$SOURCE" "$SNAPSHOT" "$VERSIONS" "$TAG" <<'PY'
import json
import re
import sys
from pathlib import Path

source, snapshot, versions_path, tag = sys.argv[1:]
data = json.loads(Path(versions_path).read_text(encoding="utf-8"))
versions = data["versions"]
if tag in versions:
    raise SystemExit(f"{versions_path} already lists {tag}")


def replace(text, old, new):
    if old not in text:
        raise SystemExit(f"{source}: expected markup not found: {old}")
    return text.replace(old, new, 1)


page = Path(source).read_text(encoding="utf-8")
# The snapshot lives one directory deeper than the source.
page = re.sub(
    r'\b(href|src)="(?![a-z]+:|//|/|#)(?:\./)?([^"]*)"',
    lambda m: f'{m[1]}="../{m[2]}"',
    page,
)
page = replace(page, "</title>", f" ({tag})</title>")
page = replace(
    page,
    'data-current="latest">Version: ',
    f'data-current="{tag}">Version: {tag}, or ',
)
page = replace(
    page,
    "</h1>",
    f'</h1>\n<p class="frozen">Frozen at {tag}. '
    '<a href="../docs.html">See the latest docs</a>.</p>',
)

versions.insert(0, tag)
versions.sort(key=lambda v: tuple(map(int, v[1:].split("."))), reverse=True)
Path(snapshot).write_text(page, encoding="utf-8")
Path(versions_path).write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")
print(f"froze docs for {tag}")
PY

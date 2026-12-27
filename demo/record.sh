#!/usr/bin/env bash
# Records demo/oldowan.tape in a throwaway environment.
# Usage: demo/record.sh   (needs vhs, ttyd, ffmpeg, python3, cargo)
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

cargo build --release --quiet

# Fixed path so the recording never shows the real home directory.
WORK=/tmp/oldowan-demo
if [ -L "$WORK" ] || { [ -e "$WORK" ] && { [ ! -d "$WORK" ] || [ "$(stat -c %u "$WORK")" != "$(id -u)" ]; }; }; then
  echo "refusing to use $WORK: not a plain directory owned by you" >&2
  exit 1
fi
clean() { [ -d "$WORK" ] && [ ! -L "$WORK" ] && rm -rf "$WORK"; return 0; }
clean
trap clean EXIT
mkdir -p "$WORK/bin" "$ROOT/demo/out" "$ROOT/website/assets"
ln -s "$ROOT/target/release/oldowan" "$WORK/bin/oldowan"

cat > "$WORK/genpass.py" <<'PY'
import secrets, string, sys
alphabet = string.ascii_letters + string.digits
print("".join(secrets.choice(alphabet) for _ in range(int(sys.argv[1]))))
PY
cat > "$WORK/jsonfmt.py" <<'PY'
import json, sys
print(json.dumps(json.load(sys.stdin), indent=2))
PY

export HOME="$WORK" OLDOWAN_HOME="$WORK/.oldowan" CACHE="$WORK/.oldowan/cache/tools"
export PATH="$WORK/bin:/usr/local/bin:/usr/bin:/bin" LANG=C.UTF-8
unset HISTFILE

vhs demo/oldowan.tape
demo/captions.sh

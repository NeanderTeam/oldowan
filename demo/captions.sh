#!/usr/bin/env bash
# Adds a caption strip under the raw VHS recording and writes website/assets/demo.*
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
STRIP=64
FONT=/usr/share/fonts/TTF/JetBrainsMono-Bold.ttf
[ -f "$FONT" ] || { echo "missing font $FONT (install JetBrains Mono)" >&2; exit 1; }
RAW=demo/out/raw.webm
[ -s "$RAW" ] || { echo "run demo/record.sh first" >&2; exit 1; }

dur=$(ffprobe -v error -show_entries format=duration -of csv=p=0 "$RAW")
python3 -I demo/captions.py demo/oldowan.tape "$dur" > demo/out/captions.txt
H=$(ffprobe -v error -select_streams v:0 -show_entries stream=height -of csv=p=0 "$RAW")
vf="pad=iw:ih+$STRIP:0:0:color=#f2b552"
while read -r a b text; do
  vf+=",drawtext=fontfile=$FONT:text='${text//\'/}':fontsize=24:fontcolor=#140706:x=24:y=$((H + 20)):enable='between(t,$a,$b)'"
done < demo/out/captions.txt

ffmpeg -v error -y -i "$RAW" -vf "$vf" -c:v libvpx-vp9 -crf 34 -b:v 0 -pix_fmt yuv420p website/assets/demo.webm
ffmpeg -v error -y -i website/assets/demo.webm -vf "split[a][b];[a]palettegen=max_colors=96:stats_mode=diff[p];[b][p]paletteuse=dither=none" website/assets/demo.gif
# Poster: the refusal, for reduced motion and before playback.
ffmpeg -v error -y -sseof -1 -i website/assets/demo.webm -frames:v 1 -update 1 website/assets/demo-poster.png

#!/usr/bin/env bash
# Renders the three films: ffv1 master (deterministic virtual clock, SkiaCpu) -> H.264 + music -> docs/media.
# Masters and intermediates land in the build cache, never in this source dir.
# usage: render.sh [lean|godel|physlib ...]   (default: all three)
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
SITE="$HERE/.."
CACHE=$HOME/.hermes/profiles/<private:profile-name>/cache/film-build-t_30b205d3
BIN=$CACHE/target/release/phys-films
FF=${FFMPEG:-$HOME/.hermes/tools/ffmpeg-9.0.1-darwin-arm64/ffmpeg}
AUD="$SITE/.dream-loop/audio"
OUT="$SITE/docs/media"
mkdir -p "$CACHE/out" "$OUT"
FILMS=("$@"); [ ${#FILMS[@]} -eq 0 ] && FILMS=(lean godel physlib)
cd "$HERE"
for f in "${FILMS[@]}"; do
  case $f in
    lean)    NAME=film-lean-misconceptions;  TRACK="Clean Soul";          OFF=2.986; POSTER=35 ;;
    godel)   NAME=film-godel-raychaudhuri;   TRACK="Floating Cities";     OFF=1.043; POSTER=44 ;;
    physlib) NAME=film-physlib-discoveries;  TRACK="Hiding Your Reality"; OFF=0.047; POSTER=30 ;;
  esac
  M="$CACHE/out/$f.mkv"
  echo "== render $f"
  FILM=$f "$BIN" render -o "$M" 2>&1 | tail -2
  DUR=$("/opt/homebrew/bin/ffprobe" -v error -show_entries format=duration -of csv=p=0 "$M")
  FADE=$(awk -v d="$DUR" 'BEGIN{printf "%.3f", d-2.5}')
  echo "== encode $f (dur $DUR)"
  "$FF" -v error -y -i "$M" -ss "$OFF" -i "$AUD/$TRACK.mp3" \
    -vf "settb=1/30,setpts=N,format=yuv420p" -r 30 -fps_mode cfr \
    -af "atrim=duration=$DUR,afade=t=in:st=0:d=0.4,afade=t=out:st=$FADE:d=2.5,loudnorm=I=-16:TP=-1.5:LRA=11" -ar 48000 -ac 2 \
    -c:v libx264 -profile:v high -preset slow -tune stillimage -crf 20 -colorspace bt709 -color_primaries bt709 -color_trc bt709 \
    -c:a aac -b:a 192k -movflags +faststart -map 0:v -map 1:a -t "$DUR" "$OUT/$NAME.mp4"
  "$FF" -v error -y -ss "$POSTER" -i "$OUT/$NAME.mp4" -frames:v 1 -vf scale=1280:720 -c:v libwebp -quality 84 "$OUT/$NAME.webp"
  ls -la "$OUT/$NAME".*
done

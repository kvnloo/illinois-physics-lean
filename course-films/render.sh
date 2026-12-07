#!/usr/bin/env bash
# usage: render.sh [path ch1 ch2 ch3 break ...]  (default: all five)
# ffv1 master (virtual clock, SkiaCpu) -> H.264 + licence-clean track -> $OUT
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
LANE=$HOME/.hermes/profiles/director/cache/film-build-t_c43d9a6e
BIN=$LANE/target/release/course-films
FF=${FFMPEG:-$HOME/.hermes/tools/ffmpeg-9.0.1-darwin-arm64/ffmpeg}
FP=${FFPROBE:-/opt/homebrew/bin/ffprobe}
AUD=${AUD:-$HOME/workspace/sandbox/wt/illinois-physics-paper-site/.dream-loop/audio}
OUT=${OUT:-$HOME/workspace/assets/physics-course-films}
mkdir -p "$LANE/out" "$OUT"
FILMS=("$@"); [ ${#FILMS[@]} -eq 0 ] && FILMS=(path ch1 ch2 ch3 break)
cd "$HERE"
for f in "${FILMS[@]}"; do
  case $f in
    path)  NAME=0-the-physics-path;    TRACK="Sovereign" ;;
    ch1)   NAME=1-motion-and-force;    TRACK="Gymnopedie No 1" ;;
    ch2)   NAME=2-energy-and-oscillation; TRACK="Ossuary 1 - A Beginning" ;;
    ch3)   NAME=3-fields-light-quanta; TRACK="Dreamy Flashback" ;;
    break) NAME=4-where-proofs-break;  TRACK="Hiding Your Reality" ;;
  esac
  M="$LANE/out/$f.mkv"
  FILM=$f "$BIN" render -o "$M" 2>&1 | tail -2
  DUR=$("$FP" -v error -show_entries format=duration -of csv=p=0 "$M")
  FADE=$(awk -v d="$DUR" 'BEGIN{printf "%.3f", d-3}')
  "$FF" -v error -y -i "$M" -ss 1 -i "$AUD/$TRACK.mp3" \
    -vf "settb=1/30,setpts=N,format=yuv420p" -r 30 -fps_mode cfr \
    -af "atrim=duration=$DUR,afade=t=in:st=0:d=1,afade=t=out:st=$FADE:d=3,loudnorm=I=-16:TP=-1.5:LRA=11" -ar 48000 -ac 2 \
    -c:v libx264 -profile:v high -preset slow -crf 20 -colorspace bt709 -color_primaries bt709 -color_trc bt709 \
    -c:a aac -b:a 192k -movflags +faststart -map 0:v -map 1:a -t "$DUR" "$OUT/$NAME.mp4"
  ls -la "$OUT/$NAME.mp4"
done

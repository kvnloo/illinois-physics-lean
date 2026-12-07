#!/usr/bin/env bash
# Build the course-films renderer. Warm cargo target lives in the lane cache (delete when the lane closes).
set -euo pipefail
cd "$(dirname "$0")"
LANE=$HOME/.hermes/profiles/director/cache/film-build-t_c43d9a6e
export CARGO_TARGET_DIR=$LANE/target
export CARGO_HOME=$LANE/cargo-home
mkdir -p "$CARGO_TARGET_DIR" "$CARGO_HOME"; touch "$LANE/.keep-build"
if [ -z "${FFMPEG_DIR:-}" ]; then
  FD=$(ls -d $HOME/glide-studio/target/*/build/ffmpeg-sys-fframes-*/out/dist 2>/dev/null | head -1 || true)
  [ -n "$FD" ] && export FFMPEG_DIR=$FD
fi
exec nice -n 10 cargo build --release -j 6 --config "$HOME/glide-studio/fframes-studio.toml" "$@"

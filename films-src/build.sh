#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export CARGO_TARGET_DIR=$HOME/.hermes/profiles/<private:profile-name>/cache/film-build-t_30b205d3/target
export CARGO_HOME=$HOME/.hermes/profiles/<private:profile-name>/cache/film-build-t_30b205d3/cargo-home
mkdir -p "$CARGO_TARGET_DIR" "$CARGO_HOME"; touch "$CARGO_TARGET_DIR/../.keep-build"
if [ -z "${FFMPEG_DIR:-}" ]; then
  FD=$(ls -d $HOME/glide-studio/target/*/build/ffmpeg-sys-fframes-*/out/dist 2>/dev/null | head -1 || true)
  [ -n "$FD" ] && export FFMPEG_DIR=$FD
fi
exec nice -n 10 cargo build --release -j 6 --config "$HOME/glide-studio/fframes-studio.toml" "$@"

#!/usr/bin/env sh
set -eu

cd "$(dirname "$0")/.."
mkdir -p target/profiling

if ! command -v valgrind >/dev/null 2>&1; then
  echo "Valgrind is required but was not found in PATH." >&2
  echo "On Debian/Ubuntu/WSL: sudo apt-get install valgrind" >&2
  exit 127
fi

cargo build --release --example profile_codec

case "${1:-callgrind}" in
  valgrind)
    valgrind --tool=memcheck --leak-check=full --show-leak-kinds=all \
      --error-exitcode=99 target/release/examples/profile_codec
    ;;
  callgrind)
    valgrind --tool=callgrind --cache-sim=yes --branch-sim=yes \
      --callgrind-out-file=target/profiling/callgrind.out \
      target/release/examples/profile_codec
    echo "Callgrind report: target/profiling/callgrind.out"
    ;;
  *)
    echo "usage: scripts/profile.sh [valgrind|callgrind]" >&2
    exit 2
    ;;
esac

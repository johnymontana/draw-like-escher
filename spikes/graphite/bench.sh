#!/bin/sh
# Frame-time runs of the graphite prototype (I-graphite-prototype); see
# docs/evidence/graphite-prototype.md. Run from the workspace root:
#
#   spikes/graphite/bench.sh <debug|release> <out-dir> [extra prototype options]
#
# Every run opens a 980 x 720 window, warms up for 1 s, plays the last 24 strokes at
# 260 ms per stroke plus a 90 ms gap over the rest already finished, redraws the finished
# patch every frame for 4 s, writes <out-dir>/<build>-<cache>-<strokes>.json and quits.
# STROKES and CACHES override the defaults. Summarise with spikes/graphite/summarize.py.
set -eu
build=${1:?debug or release}
out=${2:?output directory}
shift 2
strokes=${STROKES:-100 300 600 1200}
caches=${CACHES:-none paths chunks}
if [ "$build" = release ]; then flag=--release; else flag=; fi
cargo build --locked --offline $flag -p drawing-studio --example graphite_prototype
bin=target/$build/examples/graphite_prototype
mkdir -p "$out"
for n in $strokes; do
  for cache in $caches; do
    json="$out/$build-$cache-$n.json"
    echo "$build $cache $n -> $json"
    "$bin" --strokes "$n" --cache "$cache" --animate 24 --bench 4 --out "$json" "$@" \
      > "$out/$build-$cache-$n.log" 2>&1 &
    pid=$!
    # A run takes about 14 s; stop a stuck one after 180 s.
    i=0
    while kill -0 "$pid" 2>/dev/null; do
      i=$((i + 1))
      if [ "$i" -gt 180 ]; then kill "$pid"; echo "  stopped after 180 s"; break; fi
      sleep 1
    done
    wait "$pid" 2>/dev/null || true
  done
done

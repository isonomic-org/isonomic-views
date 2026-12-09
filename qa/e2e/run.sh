#!/usr/bin/env bash
# Copyright 2026 Anud Inc.
# SPDX-License-Identifier: GPL-3.0-or-later
#
# One machine's end-to-end run of the demo app: every case in
# examples/host-demo/tests/e2e.rs, with a PNG of every step, a video of every
# case when ffmpeg is there, and status.md, a table of the results.
#
#   qa/e2e/run.sh <out-dir> [--include-ignored] [case-filter]
#
# --include-ignored also runs the cases that wait on a known issue; their
# failures are reported but do not fail the run. Set QA_E2E_PROFILE=debug to
# run an unoptimised build (the default is release, as an app ships).
set -uo pipefail

out=${1:?usage: qa/e2e/run.sh <out-dir> [--include-ignored] [case-filter]}
shift
mkdir -p "$out"
out=$(cd "$out" && pwd)
profile=${QA_E2E_PROFILE:-release}
flags=()
[ "$profile" = release ] && flags+=(--release)

os=$(uname -s)
arch=$(uname -m)
echo "e2e on $os $arch, $profile build, into $out"

code=0
HOST_DEMO_E2E_OUT="$out/cases" cargo test "${flags[@]}" -p views-host-demo --test e2e -- "$@" \
  > "$out/e2e.log" 2>&1 || code=$?
grep -E '^(case|e2e:)' "$out/e2e.log" || tail -40 "$out/e2e.log"

videos=0
if command -v ffmpeg > /dev/null 2>&1; then
  mkdir -p "$out/videos"
  for dir in "$out"/cases/*/; do
    name=$(basename "$dir")
    [ -f "$dir/frame-000.png" ] || continue
    # Two frames a second, so each step can be read; even sizes for H.264.
    if ffmpeg -loglevel error -y -framerate 2 -i "$dir/frame-%03d.png" \
      -vf "scale=trunc(iw/2)*2:trunc(ih/2)*2" -c:v libx264 -pix_fmt yuv420p \
      "$out/videos/$name.mp4"; then
      videos=$((videos + 1))
    fi
  done
fi

{
  echo "## Views e2e: $os $arch"
  echo
  echo "$profile build, $(date -u +%Y-%m-%dT%H:%MZ), exit $code, $videos videos"
  echo
  echo "| Case | Result | Issue | Note |"
  echo "| --- | --- | --- | --- |"
  if [ -f "$out/cases/results.tsv" ]; then
    # awk, not read: a tab is whitespace to read, so an empty column would vanish.
    tail -n +2 "$out/cases/results.tsv" | awk -F'\t' '{
      note = substr($4, 1, 160); gsub(/\|/, "\\|", note)
      printf "| %s | %s | %s | %s |\n", $1, $2, $3, note
    }'
  else
    echo "| (no results) | the build or the run failed: see e2e.log | | |"
  fi
} > "$out/status.md"
exit $code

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
mkdir -p "$out" || exit 1
out=$(cd "$out" && pwd) || exit 1
profile=${QA_E2E_PROFILE:-release}
flags=()
[ "$profile" = release ] && flags+=(--release)

os=$(uname -s)
arch=$(uname -m)
echo "e2e on $os $arch, $profile build, into $out"

if [[ ${RUNNER_OS:-} == Windows ]]; then
  tools=$(mktemp -d) || exit 1
  bash qa/e2e/windows-tools.sh "$tools" || exit 1
  export PATH="$tools:$tools/x64:$PATH"
  export VK_LOADER_DEBUG=error,warn,driver
  export VK_DRIVER_FILES="$(cygpath -w "$tools/x64/lvp_icd.x86_64.json")"
fi

code=0
HOST_DEMO_E2E_OUT="$out/cases" cargo test "${flags[@]}" -p views-host-demo --test e2e -- "$@" \
  > "$out/e2e.log" 2>&1 || code=$?
grep -E '^(case|e2e:)' "$out/e2e.log" || tail -40 "$out/e2e.log"

videos=0
expected=0
if awk -f qa/e2e/recordings.awk "$out/e2e.log" "$out/cases/results.tsv" > "$out/recordings.tsv"; then
  mkdir -p "$out/videos" || exit 1
  while read -r name steps; do
    expected=$((expected + 1))
    dir="$out/cases/$name"
    if ! awk '($1 != sprintf("%03d", NR-1)) {exit 1} END {if (NR != count) exit 1}' \
      count="$steps" "$dir/steps.txt"; then
      echo "$name: step log does not match $steps attempts" >&2
      code=1
    fi
    command -v ffmpeg > /dev/null 2>&1 || continue
    # Two frames a second, so each step can be read; even sizes for H.264.
    if ffmpeg -nostdin -loglevel error -xerror -y -framerate 2 -i "$dir/frame-%03d.png" \
      -vf "scale=trunc(iw/2)*2:trunc(ih/2)*2" -c:v libx264 -pix_fmt yuv420p \
      "$out/videos/$name.mp4"; then
      # FFmpeg can stop at the first missing PNG and still exit successfully.
      frames=$(ffmpeg -nostdin -loglevel error -xerror -i "$out/videos/$name.mp4" \
        -map 0:v:0 -vsync 0 -f framemd5 - | awk '/^0,/ {n++} END {print n+0}') || continue
      if [[ $frames == "$steps" ]]; then
        videos=$((videos + 1))
      else
        echo "$name: decoded $frames frames for $steps steps" >&2
      fi
    fi
  done < "$out/recordings.tsv"
else
  echo "Recording results do not match the selected cases" >&2
  if [[ $code == 0 ]]; then code=1; fi
fi

if [[ ${GITHUB_ACTIONS:-} == true && $code == 0 ]]; then
  if [[ $videos == 0 || $videos != "$expected" ]]; then
    echo "Incomplete recording: $videos videos for $expected cases" >&2
    code=1
  fi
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
} > "$out/status.md" || exit 1
exit $code

#!/usr/bin/env bash
# Usage: scripts/new-day.sh [DAY]   (defaults to today's day of the month)
# Creates src/bin/dayNN.rs from the template (if missing) and downloads
# inputs/dayNN.txt using your session cookie from $AOC_SESSION or ./.session.
set -euo pipefail
cd "$(dirname "$0")/.."

day=$((10#${1:-$(date +%d)}))
dd=$(printf '%02d' "$day")
src="src/bin/day$dd.rs"
inp="inputs/day$dd.txt"

if [[ ! -f "$src" ]]; then
  sed "s/__DAY__/$day/" scripts/template.rs > "$src"
  echo "created $src"
fi

if [[ -s "$inp" ]]; then
  echo "$inp already present"
  exit 0
fi

session="${AOC_SESSION:-$(cat .session 2>/dev/null || true)}"
if [[ -z "$session" ]]; then
  echo "no session cookie: set AOC_SESSION or put it in .session" >&2
  exit 1
fi

mkdir -p inputs
status=$(curl -sS -o "$inp.tmp" -w '%{http_code}' \
  -A "${AOC_USER_AGENT:-aoc2026-rust-input-fetcher}" \
  -b "session=$session" \
  "https://adventofcode.com/2026/day/$day/input")
if [[ "$status" != 200 ]]; then
  echo "download failed (HTTP $status): $(head -c 200 "$inp.tmp")" >&2
  rm -f "$inp.tmp"
  exit 1
fi
mv "$inp.tmp" "$inp"
echo "downloaded $inp ($(wc -l < "$inp" | tr -d ' ') lines)"

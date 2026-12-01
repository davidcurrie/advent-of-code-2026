# Advent of Code 2026 — Rust

## Each day

```bash
scripts/new-day.sh 1          # creates src/bin/day01.rs and downloads inputs/day01.txt
cargo test --bin day01        # run against the example pasted into the test
cargo run --release --bin day01
```

The input download needs your adventofcode.com `session` cookie, either in
`$AOC_SESSION` or in a `.session` file here (both git-ignored). Puzzles unlock
at midnight US Eastern (05:00 UK time).

## Layout

- `src/lib.rs` — shared helpers: `input`, `run` (prints answer and timing), `ints`, `grid`
- `src/bin/dayNN.rs` — one binary per day, with `part1`, `part2` and example tests
- `scripts/template.rs` — the starting point for each day

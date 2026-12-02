# aoc-2026

Advent of Code 2026, in Rust and C, driven by one CLI.

## Usage

`./aoc` works from any directory (`cargo aoc` is an alias inside the repo).
`cargo install --path cli` puts `aoc` on your `PATH`.

```sh
aoc new [DAY]         # create rust/src/days/dayNN.rs + c/dayNN.c, fetch input and example
aoc new 3 -l c        # only one language
aoc fetch [DAY]       # (re)download input / example / accepted answers
aoc run [DAY]         # run both parts in every language the day has
aoc run 3 -p 2 -l rust -e        # part 2, Rust only, on the example
aoc run 3 -i example2            # on data/day03/example2.txt
aoc run 3 -c '1\n2\n3'           # on text given right in the command
pbpaste | aoc run 3 -i -         # on stdin
aoc run 3 --debug     # unoptimized; C gets ASan + UBSan
aoc test [DAY]        # check against known answers (all days when DAY is omitted)
aoc bench [DAY]       # timing statistics + heap usage (-t SECS per part)
aoc submit [DAY]      # run the next unsolved part and submit its answer
aoc list              # days, languages, stars
```

`DAY` defaults to the latest day with a solution (`new`: today's puzzle).

## Layout

| Path | What |
| --- | --- |
| `rust/src/days/dayNN.rs` | Rust solutions: `pub fn part1(input: &str) -> impl Display` and `part2`. Picked up automatically by `rust/build.rs`. |
| `c/dayNN.c` | C solutions: `int64_t part1(const char *input, size_t len)` and `part2`; `aoc_answer("...")` for non-integer answers. See `c/aoc.h`. |
| `c/util.h` | C helpers: string views and line/integer parsing, grids, `Vec(T)`, hash map/set, heap, deque, union-find, math. Overview at the top of the file. |
| `templates/` | What `aoc new` copies. Edit freely. |
| `data/dayNN/` | Inputs and answers. Not committed. |
| `cli/` | The `aoc` tool. |

Leave a part as `todo!()` / `TODO()` and it shows up as "todo" rather than a failure.

## Data and answers

Each `data/dayNN/<name>.txt` can have a `<name>.ans` beside it: part 1's answer on line 1,
part 2's on line 2, `-` for unknown. `aoc test` runs every input that has one, and `run` /
`bench` mark answers ✓ or ✗ against it.

- `input.ans` is filled in by `aoc submit` when an answer is accepted, or by `aoc fetch`.
- `example.txt` / `example.ans` are scraped guesses (first code block, last highlighted
  value). Check them, and add more examples as `example2.txt` etc. when needed.

The session cookie lives in `.env` as `AOC_SESSION=...` (or the environment variable).

## Benchmarks

Timing happens inside the process, around the solution function only: no process start-up,
file reading or output. The first run is a warm-up; very fast solutions are timed in batches.
Heap usage (peak live bytes, total bytes, allocation count) comes from one separate untimed
run. In C it covers `malloc` / `calloc` / `realloc` / `free` called from the solution file.

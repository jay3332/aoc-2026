# aoc-2026

Advent of Code 2026

## Usage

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

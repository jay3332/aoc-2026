// Interface between a day's solution (dayNN.c) and the harness (aoc.c).
#ifndef AOC_H
#define AOC_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

// Every dayNN.c defines both. `input` is the whole puzzle input and is NUL-terminated;
// `len` does not count the terminator. The return value is the answer.
int64_t part1(const char *input, size_t len);
int64_t part2(const char *input, size_t len);

// For answers that are not integers: sets the answer printf-style.
// When called, the part's return value is ignored.
[[gnu::format(printf, 1, 2)]] void aoc_answer(const char *fmt, ...);

// Marks a part as not written yet; the CLI shows it as "todo" instead of a failure.
[[noreturn]] void aoc_todo(void);
#define TODO() aoc_todo()

// Heap tracking for `aoc bench`: solutions get counting wrappers around the allocator.
// Memory obtained any other way (strdup, mmap, ...) is not counted.
void *aoc_malloc(size_t size);
void *aoc_calloc(size_t count, size_t size);
void *aoc_realloc(void *ptr, size_t size);
void aoc_free(void *ptr);

#ifndef AOC_HARNESS
#define malloc(size) aoc_malloc(size)
#define calloc(count, size) aoc_calloc(count, size)
#define realloc(ptr, size) aoc_realloc(ptr, size)
#define free(ptr) aoc_free(ptr)
#endif

#endif

// Day 1: https://adventofcode.com/2026/day/1

#include "aoc.h"
#include "util.h"

#define ID_COUNT 1000

static void parse_freq(const char *input, size_t len, i64 *freq) {
    FOR_LINES(line, str(input, len)) {
        i64 id = str_to_int(line);
        ASSERT(id >= 0 && id < ID_COUNT);
        ++freq[id];
    }
}

int64_t part1(const char *input, size_t len) {
    i64 freq[ID_COUNT] = {0};
    parse_freq(input, len, freq);

    i64 ia, ib, ic;
    i64 ca, cb, cc;
    i64 count;

    ia = ib = ic = -1;
    ca = cb = cc = 0;
    for (i64 id = 0; id < ID_COUNT; ++id) {
        count = freq[id];
        if (id == ia || id == ib || id == ic)
            continue;

        if (count > ca)
            cc = cb, cb = ca, ca = count, ic = ib, ib = ia, ia = id;
        else if (count > cb)
            cc = cb, cb = count, ic = ib, ib = id;
        else if (count > cc)
            cc = count, ic = id;
    }

    return ia * ib * ic;
}

int64_t part2(const char *input, size_t len) {
    i64 freq[ID_COUNT] = {0};
    parse_freq(input, len, freq);

    i64 ia, ib, ic;
    i64 ca, cb, cc;
    i64 count;

    ia = ib = ic = -1;
    ca = cb = cc = UINT_MAX;
    for (i64 id = 0; id < ID_COUNT; ++id) {
        count = freq[id];
        if (!count)
            continue;
        if (id == ia || id == ib || id == ic)
            continue;

        if (count < ca)
            cc = cb, cb = ca, ca = count, ic = ib, ib = ia, ia = id;
        else if (count < cb)
            cc = cb, cb = count, ic = ib, ib = id;
        else if (count < cc)
            cc = count, ic = id;
    }

    return ia * ib * ic;
}

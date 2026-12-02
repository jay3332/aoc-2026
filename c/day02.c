// Day 2: https://adventofcode.com/2026/day/2

#include "aoc.h"
#include "util.h"

static const char LOOKUP[256] = {['r'] = 6, ['o'] = 1, ['y'] = 2,
                                 ['g'] = 3, ['b'] = 4, ['v'] = 5};

static i64 get_step(i64 a) {
    i64 out = mod(a, 6);
    return out ? out : 6;
}

int64_t part1(const char *input, size_t len) {
    i64 tgt, cur = 0;
    for (size_t i = 0; i < len; ++i) {
        tgt = LOOKUP[(size_t)input[i]];
        if (!tgt)
            continue;
        cur += get_step(tgt - cur);
    }
    return cur;
}

int64_t part2(const char *input, size_t len) {
    i64 freq[7] = {0}, tgt;

    size_t i, n = 0;
    for (i = 0; i < len; ++i) {
        tgt = LOOKUP[(size_t)input[i]];
        if (!tgt)
            continue;
        ++freq[tgt], ++n;
    }

    i64 cur = 0;
    for (i = 0; i < n; ++i) {
        // find largest tgt that we can still use
        for (tgt = get_step(cur); freq[tgt] == 0; tgt = get_step(--tgt))
            /* :) */;
        cur += get_step(tgt - cur);
        --freq[tgt];
    }
    return cur;
}

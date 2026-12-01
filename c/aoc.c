// Harness for the C solutions; linked with exactly one dayNN.c. Driven by the `aoc` CLI.
//
// usage: dayNN <part> <input-file>
//   AOC_RESULT=<file>   write the answer and timings there instead of stdout
//   AOC_BENCH=<secs>    re-run the solution for about that long and report statistics,
//                       plus heap usage of a single (untimed) run
//
// Exit codes: 2 = bad usage, 3 = part hit TODO().

#define _DEFAULT_SOURCE // clock_gettime on glibc
#define AOC_HARNESS
#include "aoc.h"

#include <math.h>
#include <stdarg.h>
#include <time.h>

#ifdef __APPLE__
#include <malloc/malloc.h>
#define usable_size(ptr) malloc_size(ptr)
#else
#include <malloc.h>
#define usable_size(ptr) malloc_usable_size(ptr)
#endif

// Heap activity is only counted while `tracking` is on; timed runs just pay for the branch.
// Sizes are the allocator's usable sizes, since free() is not told the requested one.
static bool tracking;
static long long allocs, alloc_bytes, live, peak;

static void track(void *ptr) {
    if (!tracking || !ptr) return;
    allocs++;
    alloc_bytes += (long long)usable_size(ptr);
    live += (long long)usable_size(ptr);
    if (live > peak) peak = live;
}

static void untrack(void *ptr) {
    if (tracking && ptr) live -= (long long)usable_size(ptr);
}

void *aoc_malloc(size_t size) {
    void *ptr = malloc(size);
    track(ptr);
    return ptr;
}

void *aoc_calloc(size_t count, size_t size) {
    void *ptr = calloc(count, size);
    track(ptr);
    return ptr;
}

void *aoc_realloc(void *ptr, size_t size) {
    untrack(ptr);
    ptr = realloc(ptr, size);
    track(ptr);
    return ptr;
}

void aoc_free(void *ptr) {
    untrack(ptr);
    free(ptr);
}

static char answer[4096];
static bool answer_set;

void aoc_answer(const char *fmt, ...) {
    va_list args;
    va_start(args, fmt);
    vsnprintf(answer, sizeof answer, fmt, args);
    va_end(args);
    answer_set = true;
}

void aoc_todo(void) {
    exit(3);
}

static int64_t now_ns(void) {
#ifdef __APPLE__
    // CLOCK_MONOTONIC only has microsecond resolution on macOS.
    return (int64_t)clock_gettime_nsec_np(CLOCK_UPTIME_RAW);
#else
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (int64_t)ts.tv_sec * 1000000000 + ts.tv_nsec;
#endif
}

static char *read_file(const char *path, size_t *len) {
    FILE *file = fopen(path, "rb");
    if (!file) return NULL;
    fseek(file, 0, SEEK_END);
    long size = ftell(file);
    rewind(file);
    char *buf = malloc((size_t)size + 1);
    if (!buf || fread(buf, 1, (size_t)size, file) != (size_t)size) return NULL;
    fclose(file);
    buf[size] = '\0';
    *len = (size_t)size;
    return buf;
}

int main(int argc, char **argv) {
    int part = argc == 3 ? atoi(argv[1]) : 0;
    if (part != 1 && part != 2) {
        fprintf(stderr, "usage: %s <part> <input-file>\n", argv[0]);
        return 2;
    }
    size_t len;
    char *input = read_file(argv[2], &len);
    if (!input) {
        fprintf(stderr, "cannot read %s\n", argv[2]);
        return 2;
    }
    int64_t (*solve)(const char *, size_t) = part == 1 ? part1 : part2;

    int64_t start = now_ns();
    int64_t value = solve(input, len);
    double first = (double)(now_ns() - start);
    if (!answer_set) snprintf(answer, sizeof answer, "%lld", (long long)value);

    long long iters = 1;
    double mean = first, min = first, max = first, stddev = 0;

    const char *bench = getenv("AOC_BENCH");
    if (bench) {
        // The first run above doubles as warm-up and is not part of the statistics.
        // Heap usage comes from one more untimed run, so tracking never skews the timings.
        tracking = true;
        solve(input, len);
        tracking = false;

        // Very fast solutions are timed in batches so each sample is well above the clock's resolution.
        long long batch = (long long)(50000.0 / (first < 1 ? 1 : first));
        batch = batch < 1 ? 1 : batch > 1000000 ? 1000000 : batch;

        double budget = atof(bench) * 1e9, m2 = 0;
        long long samples = 0;
        volatile int64_t sink;
        mean = 0, min = INFINITY, max = 0;
        int64_t bench_start = now_ns();
        while (samples < 3 || (double)(now_ns() - bench_start) < budget) {
            start = now_ns();
            for (long long i = 0; i < batch; i++) sink = solve(input, len);
            double sample = (double)(now_ns() - start) / (double)batch;

            samples++;
            double delta = sample - mean;
            mean += delta / (double)samples;
            m2 += delta * (sample - mean);
            if (sample < min) min = sample;
            if (sample > max) max = sample;
        }
        iters = samples * batch;
        (void)sink;
        stddev = sqrt(m2 / (double)(samples - 1));
    }

    const char *result = getenv("AOC_RESULT");
    if (!result) {
        printf("%s\n(%.0f ns)\n", answer, mean);
        return 0;
    }
    FILE *out = fopen(result, "w");
    if (!out) {
        fprintf(stderr, "cannot write %s\n", result);
        return 2;
    }
    fprintf(out, "iters=%lld\nmean_ns=%f\nmin_ns=%f\nmax_ns=%f\nstddev_ns=%f\n", iters, mean, min, max, stddev);
    if (bench) fprintf(out, "allocs=%lld\nalloc_bytes=%lld\npeak_bytes=%lld\n", allocs, alloc_bytes, peak);
    fprintf(out, "---\n%s", answer);
    fclose(out);
    return 0;
}

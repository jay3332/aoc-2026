// Helpers for C solutions: string views and input parsing, grids, containers, math.
// Header-only; include after "aoc.h" so allocations show up in `aoc bench`.
//
//   Str        string views: lines, tokens, integers           (FOR_LINES, str_next_int, ...)
//   Grid       character grids, directions, flood-fill BFS     (grid_parse, DX4/DY4, grid_bfs)
//   Vec(T)     growable array of any type                      (vec_push, vec_pop, ...)
//   Map / Set  u64 -> i64 hash map                             (map_ptr, map_get, set_add, ...)
//   Heap       min-heap of (key, value) pairs                  (heap_push, heap_pop)
//   Deque      double-ended queue of i64                       (dq_push_back, dq_pop_front, ...)
//   Dsu        union-find                                      (dsu_union, dsu_find)
//   misc       MIN/MAX/SWAP, gcd/lcm/mod_pow, sorting, searching, permutations
#ifndef UTIL_H
#define UTIL_H

#include "aoc.h"

#include <ctype.h>
#include <limits.h>

// ---------------------------------------------------------------------------------------
// Types, constants and macros
// ---------------------------------------------------------------------------------------

typedef int8_t i8;
typedef int16_t i16;
typedef int32_t i32;
typedef int64_t i64;
typedef uint8_t u8;
typedef uint16_t u16;
typedef uint32_t u32;
typedef uint64_t u64;
typedef size_t usize;
typedef double f64;

#define I64_MAX INT64_MAX
#define I64_MIN INT64_MIN
// "Infinity" that can still be added to itself without overflowing.
#define INF ((i64)1 << 60)

#undef MIN
#undef MAX
// These evaluate each argument exactly once.
#define MIN(a, b) ({ typeof(a) _a = (a); typeof(b) _b = (b); _a < _b ? _a : _b; })
#define MAX(a, b) ({ typeof(a) _a = (a); typeof(b) _b = (b); _a > _b ? _a : _b; })
#define ABS(a) ({ typeof(a) _a = (a); _a < 0 ? -_a : _a; })
#define SIGN(a) ({ typeof(a) _a = (a); (_a > 0) - (_a < 0); })
#define CLAMP(x, lo, hi) MIN(MAX(x, lo), hi)
#define SWAP(a, b) do { typeof(a) _tmp = (a); (a) = (b); (b) = _tmp; } while (0)
// Number of elements of a real array (not a pointer).
#define LEN(array) (sizeof(array) / sizeof *(array))
// Packs two 32-bit values (e.g. coordinates) into one map key.
#define PACK2(a, b) ((u64)(u32)(a) << 32 | (u64)(u32)(b))
#define UNPACK_HI(key) ((i32)((u64)(key) >> 32))
#define UNPACK_LO(key) ((i32)(u32)(key))

// Prints a message with file and line, then aborts.
#define PANIC(...) (fprintf(stderr, "%s:%d: ", __FILE__, __LINE__), fprintf(stderr, __VA_ARGS__), fputc('\n', stderr), abort())
#define ASSERT(cond) ((cond) ? (void)0 : PANIC("assertion failed: %s", #cond))
// Debug print to stderr, so it never mixes with the answer.
#define DBG(...) fprintf(stderr, __VA_ARGS__)

// Allocation that aborts instead of returning NULL. `xalloc` zeroes the memory.
static inline void *xalloc(usize count, usize size) {
    void *ptr = calloc(count ? count : 1, size ? size : 1);
    if (!ptr) PANIC("out of memory");
    return ptr;
}

static inline void *xrealloc(void *ptr, usize size) {
    ptr = realloc(ptr, size ? size : 1);
    if (!ptr) PANIC("out of memory");
    return ptr;
}

// ---------------------------------------------------------------------------------------
// Math
// ---------------------------------------------------------------------------------------

static inline i64 gcd(i64 a, i64 b) {
    a = ABS(a), b = ABS(b);
    while (b) {
        i64 t = a % b;
        a = b, b = t;
    }
    return a;
}

static inline i64 lcm(i64 a, i64 b) {
    return a && b ? ABS(a / gcd(a, b) * b) : 0;
}

// Remainder that is always in [0, m), unlike `%` for negative `a`.
static inline i64 mod(i64 a, i64 m) {
    i64 r = a % m;
    return r < 0 ? r + m : r;
}

static inline i64 ipow(i64 base, u64 exp) {
    i64 result = 1;
    for (; exp; exp >>= 1, base *= base)
        if (exp & 1) result *= base;
    return result;
}

static inline i64 mod_mul(i64 a, i64 b, i64 m) {
    return (i64)((__int128)a * b % m);
}

static inline i64 mod_pow(i64 base, u64 exp, i64 m) {
    i64 result = 1 % m;
    for (base = mod(base, m); exp; exp >>= 1, base = mod_mul(base, base, m))
        if (exp & 1) result = mod_mul(result, base, m);
    return result;
}

// Modular inverse of `a` modulo `m`; requires gcd(a, m) == 1.
static inline i64 mod_inv(i64 a, i64 m) {
    i64 r0 = mod(a, m), r1 = m, s0 = 1, s1 = 0;
    while (r1) {
        i64 q = r0 / r1, t = r0 - q * r1;
        r0 = r1, r1 = t;
        t = s0 - q * s1, s0 = s1, s1 = t;
    }
    return mod(s0, m);
}

// Largest r with r * r <= n.
static inline i64 isqrt(i64 n) {
    i64 r = (i64)__builtin_sqrtl((long double)n);
    while (r * r > n) r--;
    while ((r + 1) * (r + 1) <= n) r++;
    return r;
}

// Number of decimal digits of |n| (1 for 0).
static inline int num_digits(i64 n) {
    int digits = 1;
    for (n = ABS(n); n >= 10; n /= 10) digits++;
    return digits;
}

static inline i64 manhattan(i64 x1, i64 y1, i64 x2, i64 y2) {
    return ABS(x1 - x2) + ABS(y1 - y2);
}

// ---------------------------------------------------------------------------------------
// Arrays of i64: sorting, searching, folding, permutations
// ---------------------------------------------------------------------------------------

static inline int cmp_i64(const void *a, const void *b) {
    i64 x = *(const i64 *)a, y = *(const i64 *)b;
    return (x > y) - (x < y);
}

static inline int cmp_i64_desc(const void *a, const void *b) {
    return cmp_i64(b, a);
}

static inline void sort_i64(i64 *a, usize n) {
    qsort(a, n, sizeof *a, cmp_i64);
}

static inline void sort_i64_desc(i64 *a, usize n) {
    qsort(a, n, sizeof *a, cmp_i64_desc);
}

// In a sorted array: index of the first element >= x (n if there is none).
static inline usize lower_bound(const i64 *a, usize n, i64 x) {
    usize lo = 0, hi = n;
    while (lo < hi) {
        usize mid = lo + (hi - lo) / 2;
        if (a[mid] < x) lo = mid + 1;
        else hi = mid;
    }
    return lo;
}

// In a sorted array: index of the first element > x (n if there is none).
static inline usize upper_bound(const i64 *a, usize n, i64 x) {
    usize lo = 0, hi = n;
    while (lo < hi) {
        usize mid = lo + (hi - lo) / 2;
        if (a[mid] <= x) lo = mid + 1;
        else hi = mid;
    }
    return lo;
}

static inline i64 sum_i64(const i64 *a, usize n) {
    i64 sum = 0;
    for (usize i = 0; i < n; i++) sum += a[i];
    return sum;
}

static inline i64 min_i64(const i64 *a, usize n) {
    i64 best = I64_MAX;
    for (usize i = 0; i < n; i++) best = MIN(best, a[i]);
    return best;
}

static inline i64 max_i64(const i64 *a, usize n) {
    i64 best = I64_MIN;
    for (usize i = 0; i < n; i++) best = MAX(best, a[i]);
    return best;
}

static inline void reverse_i64(i64 *a, usize n) {
    for (usize i = 0; i < n / 2; i++) SWAP(a[i], a[n - 1 - i]);
}

// Rearranges into the next lexicographic permutation; false (and sorted again) after the last.
// Start from a sorted array to visit every permutation:  do { ... } while (next_permutation(a, n));
static inline bool next_permutation(i64 *a, usize n) {
    if (n < 2) return false;
    usize i = n - 1;
    while (i > 0 && a[i - 1] >= a[i]) i--;
    if (i == 0) {
        reverse_i64(a, n);
        return false;
    }
    usize j = n - 1;
    while (a[j] <= a[i - 1]) j--;
    SWAP(a[i - 1], a[j]);
    reverse_i64(a + i, n - i);
    return true;
}

// ---------------------------------------------------------------------------------------
// Hashing
// ---------------------------------------------------------------------------------------

static inline u64 hash_u64(u64 x) {
    x ^= x >> 30, x *= 0xbf58476d1ce4e5b9u;
    x ^= x >> 27, x *= 0x94d049bb133111ebu;
    return x ^ x >> 31;
}

static inline u64 hash_bytes(const void *data, usize len) {
    u64 hash = 0xcbf29ce484222325u;
    for (usize i = 0; i < len; i++) hash = (hash ^ ((const u8 *)data)[i]) * 0x100000001b3u;
    return hash;
}

// ---------------------------------------------------------------------------------------
// Str: a view into text (pointer + length, not NUL-terminated)
// ---------------------------------------------------------------------------------------

typedef struct {
    const char *ptr;
    usize len;
} Str;

// A Str from a string literal.
#define STR(literal) ((Str){(literal), sizeof(literal) - 1})
// printf("%.*s\n", STR_ARG(s));   or   printf(STR_FMT "\n", STR_ARG(s));
#define STR_FMT "%.*s"
#define STR_ARG(s) (int)(s).len, (s).ptr

static inline Str str(const char *ptr, usize len) {
    return (Str){ptr, len};
}

static inline Str str_from(const char *cstr) {
    return (Str){cstr, strlen(cstr)};
}

static inline bool str_eq(Str a, Str b) {
    return a.len == b.len && memcmp(a.ptr, b.ptr, a.len) == 0;
}

static inline bool str_starts_with(Str s, Str prefix) {
    return s.len >= prefix.len && memcmp(s.ptr, prefix.ptr, prefix.len) == 0;
}

static inline bool str_ends_with(Str s, Str suffix) {
    return s.len >= suffix.len && memcmp(s.ptr + s.len - suffix.len, suffix.ptr, suffix.len) == 0;
}

// Sub-view [start, end), clamped to the string.
static inline Str str_slice(Str s, usize start, usize end) {
    end = MIN(end, s.len), start = MIN(start, end);
    return (Str){s.ptr + start, end - start};
}

static inline Str str_trim(Str s) {
    while (s.len && isspace((unsigned char)s.ptr[0])) s.ptr++, s.len--;
    while (s.len && isspace((unsigned char)s.ptr[s.len - 1])) s.len--;
    return s;
}

// Index of the first match, or -1.
static inline i64 str_find_char(Str s, char c) {
    const char *hit = memchr(s.ptr, c, s.len);
    return hit ? hit - s.ptr : -1;
}

static inline i64 str_find(Str s, Str needle) {
    for (usize i = 0; i + needle.len <= s.len; i++)
        if (memcmp(s.ptr + i, needle.ptr, needle.len) == 0) return (i64)i;
    return -1;
}

static inline usize str_count_char(Str s, char c) {
    usize count = 0;
    for (usize i = 0; i < s.len; i++) count += s.ptr[i] == c;
    return count;
}

// Splits at the first `sep`. False (outputs untouched) when `sep` does not occur.
static inline bool str_split_once(Str s, Str sep, Str *left, Str *right) {
    i64 at = str_find(s, sep);
    if (at < 0) return false;
    *left = str_slice(s, 0, (usize)at);
    *right = str_slice(s, (usize)at + sep.len, s.len);
    return true;
}

// Iterative split: pops the text before the next `sep` off the front of `rest` into `token`.
// False once `rest` is used up. Empty tokens between adjacent separators are returned.
//   Str rest = text, section;
//   while (str_next_token(&rest, STR("\n\n"), &section)) { ... }
static inline bool str_next_token(Str *rest, Str sep, Str *token) {
    if (!rest->ptr) return false;
    i64 at = str_find(*rest, sep);
    if (at < 0) {
        *token = *rest;
        *rest = (Str){NULL, 0};
        return token->len > 0;
    }
    *token = str_slice(*rest, 0, (usize)at);
    *rest = str_slice(*rest, (usize)at + sep.len, rest->len);
    return true;
}

// Pops the next line off the front of `rest`. Handles a missing final newline and "\r\n";
// blank lines in the middle are returned as empty lines.
static inline bool str_next_line(Str *rest, Str *line) {
    if (rest->len == 0) return false;
    i64 at = str_find_char(*rest, '\n');
    usize end = at < 0 ? rest->len : (usize)at;
    *line = str_slice(*rest, 0, end);
    if (line->len && line->ptr[line->len - 1] == '\r') line->len--;
    *rest = str_slice(*rest, end + 1, rest->len);
    return true;
}

// for each line:    FOR_LINES(line, str(input, len)) { ... }
#define FOR_LINES(line, text) for (Str line, line##_rest = (text); str_next_line(&line##_rest, &line);)
// for each token:   FOR_SPLIT(word, line, " ") { ... }
#define FOR_SPLIT(token, text, sep) \
    for (Str token, token##_rest = (text); str_next_token(&token##_rest, STR(sep), &token);)

static inline usize str_count_lines(Str s) {
    usize count = 0;
    FOR_LINES(line, s) count++;
    return count;
}

// Pops the next integer off the front of `rest`, skipping anything before it. A '-' right
// before the digits makes it negative unless the '-' follows a digit, so "x=-5" gives -5
// while "3-5" gives 3 then 5. False when no digits are left.
static inline bool str_next_int(Str *rest, i64 *out) {
    usize i = 0;
    while (i < rest->len && !isdigit((unsigned char)rest->ptr[i])) i++;
    if (i == rest->len) {
        *rest = str_slice(*rest, i, i);
        return false;
    }
    bool negative =
        i > 0 && rest->ptr[i - 1] == '-' && !(i > 1 && isdigit((unsigned char)rest->ptr[i - 2]));
    i64 value = 0;
    for (; i < rest->len && isdigit((unsigned char)rest->ptr[i]); i++) value = value * 10 + (rest->ptr[i] - '0');
    // A '-' directly after the digits is a separator; consume it so the next call agrees.
    if (i < rest->len && rest->ptr[i] == '-') i++;
    *rest = str_slice(*rest, i, rest->len);
    *out = negative ? -value : value;
    return true;
}

// Like `str_next_int`, but every '-' is treated as a separator.
static inline bool str_next_uint(Str *rest, i64 *out) {
    while (rest->len && !isdigit((unsigned char)rest->ptr[0])) rest->ptr++, rest->len--;
    if (rest->len == 0) return false;
    *out = 0;
    for (; rest->len && isdigit((unsigned char)rest->ptr[0]); rest->ptr++, rest->len--)
        *out = *out * 10 + (rest->ptr[0] - '0');
    return true;
}

// The first integer in `s` (0 if there is none).
static inline i64 str_to_int(Str s) {
    i64 value = 0;
    str_next_int(&s, &value);
    return value;
}

// Collects up to `cap` integers from `s` into `out`; returns how many there were.
static inline usize str_ints(Str s, i64 *out, usize cap) {
    usize count = 0;
    while (count < cap && str_next_int(&s, &out[count])) count++;
    return count;
}

// NUL-terminated heap copy; free() it.
static inline char *str_dup(Str s) {
    char *copy = xalloc(s.len + 1, 1);
    memcpy(copy, s.ptr, s.len);
    return copy;
}

static inline u64 str_hash(Str s) {
    return hash_bytes(s.ptr, s.len);
}

// ---------------------------------------------------------------------------------------
// Vec(T): growable array
// ---------------------------------------------------------------------------------------
//
//   Vec(i64) nums = {0};              // or VecI64 for a type you can pass to functions
//   vec_push(&nums, 42);
//   for (usize i = 0; i < nums.len; i++) use(nums.data[i]);
//   vec_free(&nums);

#define Vec(T) struct { T *data; usize len, cap; }

typedef Vec(i64) VecI64;
typedef Vec(int) VecInt;
typedef Vec(char) VecChar;
typedef Vec(Str) VecStr;

static inline void *vec_grow_(void *data, usize *cap, usize need, usize elem_size) {
    usize new_cap = MAX(MAX(need, *cap * 2), (usize)8);
    *cap = new_cap;
    return xrealloc(data, new_cap * elem_size);
}

#define vec_reserve(v, n) \
    ((v)->cap >= (usize)(n) ? (void)0 : (void)((v)->data = vec_grow_((v)->data, &(v)->cap, (n), sizeof *(v)->data)))
#define vec_push(v, x) (vec_reserve(v, (v)->len + 1), (v)->data[(v)->len++] = (x))
#define vec_pop(v) ((v)->data[--(v)->len])
#define vec_last(v) ((v)->data[(v)->len - 1])
#define vec_clear(v) ((void)((v)->len = 0))
#define vec_free(v) (free((v)->data), (v)->data = NULL, (v)->len = (v)->cap = 0)
// for each element by pointer:   VEC_EACH(it, &nums) total += *it;
#define VEC_EACH(it, v) for (typeof((v)->data) it = (v)->data, it##_end = it + (v)->len; it < it##_end; it++)

// Every integer in `s`.
static inline VecI64 str_all_ints(Str s) {
    VecI64 out = {0};
    i64 value;
    while (str_next_int(&s, &value)) vec_push(&out, value);
    return out;
}

// Every line of `s`, as views into it.
static inline VecStr str_lines(Str s) {
    VecStr out = {0};
    FOR_LINES(line, s) vec_push(&out, line);
    return out;
}

// ---------------------------------------------------------------------------------------
// Grid: rectangular character grid
// ---------------------------------------------------------------------------------------

// Directions with y growing downwards, clockwise from up: turning right is (d + 1) % 4.
[[maybe_unused]] static const int DX4[4] = {0, 1, 0, -1};
[[maybe_unused]] static const int DY4[4] = {-1, 0, 1, 0};
// The 8 neighbours, clockwise from up.
[[maybe_unused]] static const int DX8[8] = {0, 1, 1, 1, 0, -1, -1, -1};
[[maybe_unused]] static const int DY8[8] = {-1, -1, 0, 1, 1, 1, 0, -1};
enum { DIR_UP, DIR_RIGHT, DIR_DOWN, DIR_LEFT };

// Owns a mutable copy of the cells, row by row without newlines.
typedef struct {
    char *cells;
    int w, h;
} Grid;

// Cell (x, y) as an lvalue; no bounds check.
#define GRID_AT(g, x, y) ((g)->cells[(usize)(y) * (usize)(g)->w + (usize)(x)])
// for every cell:   GRID_EACH(&g, x, y) if (GRID_AT(&g, x, y) == '#') ...
#define GRID_EACH(g, x, y) \
    for (int y = 0; y < (g)->h; y++) \
        for (int x = 0; x < (g)->w; x++)

static inline Grid grid_new(int w, int h, char fill) {
    Grid g = {xalloc((usize)w * (usize)h, 1), w, h};
    memset(g.cells, fill, (usize)w * (usize)h);
    return g;
}

// Reads lines up to the first blank line (or the end). Short lines are padded with spaces.
static inline Grid grid_parse(Str text) {
    int w = 0, h = 0;
    FOR_LINES(line, text) {
        if (line.len == 0) break;
        w = MAX(w, (int)line.len), h++;
    }
    Grid g = grid_new(w, h, ' ');
    int y = 0;
    FOR_LINES(line, text) {
        if (y == h) break;
        memcpy(&GRID_AT(&g, 0, y++), line.ptr, line.len);
    }
    return g;
}

static inline Grid grid_clone(const Grid *g) {
    Grid copy = grid_new(g->w, g->h, 0);
    memcpy(copy.cells, g->cells, (usize)g->w * (usize)g->h);
    return copy;
}

static inline void grid_free(Grid *g) {
    free(g->cells);
    *g = (Grid){0};
}

static inline bool grid_in(const Grid *g, int x, int y) {
    return x >= 0 && y >= 0 && x < g->w && y < g->h;
}

// Cell (x, y), or '\0' outside the grid.
static inline char grid_get(const Grid *g, int x, int y) {
    return grid_in(g, x, y) ? GRID_AT(g, x, y) : '\0';
}

// Position of the first `c` in reading order; false if there is none.
static inline bool grid_find(const Grid *g, char c, int *x, int *y) {
    const char *hit = memchr(g->cells, c, (usize)g->w * (usize)g->h);
    if (!hit) return false;
    *x = (int)((hit - g->cells) % g->w), *y = (int)((hit - g->cells) / g->w);
    return true;
}

static inline usize grid_count(const Grid *g, char c) {
    return str_count_char(str(g->cells, (usize)g->w * (usize)g->h), c);
}

static inline void grid_print(const Grid *g) {
    for (int y = 0; y < g->h; y++) fprintf(stderr, "%.*s\n", g->w, &GRID_AT(g, 0, y));
}

// Steps from (sx, sy) to every cell moving in 4 directions without entering `wall` cells.
// Returns w*h distances (index y * w + x), -1 where unreachable; free() it.
static inline int *grid_bfs(const Grid *g, int sx, int sy, char wall) {
    usize cells = (usize)g->w * (usize)g->h;
    int *dist = xalloc(cells, sizeof *dist), *queue = xalloc(cells, sizeof *queue);
    memset(dist, -1, cells * sizeof *dist);
    usize head = 0, tail = 0;
    dist[sy * g->w + sx] = 0;
    queue[tail++] = sy * g->w + sx;
    while (head < tail) {
        int at = queue[head++], x = at % g->w, y = at / g->w;
        for (int d = 0; d < 4; d++) {
            int nx = x + DX4[d], ny = y + DY4[d], next = ny * g->w + nx;
            if (!grid_in(g, nx, ny) || GRID_AT(g, nx, ny) == wall || dist[next] >= 0) continue;
            dist[next] = dist[at] + 1;
            queue[tail++] = next;
        }
    }
    free(queue);
    return dist;
}

// ---------------------------------------------------------------------------------------
// Map: hash map from u64 to i64 (and Set, the same thing with the values ignored)
// ---------------------------------------------------------------------------------------
//
//   Map seen = {0};
//   (*map_ptr(&seen, key))++;               // count occurrences
//   i64 n = map_get(&seen, key, 0);
//   MAP_EACH(&seen, k, v) printf("%llu: %lld\n", (unsigned long long)k, (long long)v);
//   map_free(&seen);
//
// Keys for other things: PACK2(x, y) for coordinates, str_hash(s) for strings (the map then
// only knows the hash, so two strings that collide would be merged; with 64 bits that is
// not a practical concern for puzzle inputs).

typedef struct {
    u64 *keys;
    i64 *vals;
    u8 *state; // 0 = empty, 1 = used, 2 = deleted
    usize len, filled, cap;
} Map;

typedef Map Set;

// Slot holding `key`, else the slot where it should be inserted. Requires cap > 0.
static inline usize map_slot_(const Map *m, u64 key) {
    usize mask = m->cap - 1, i = hash_u64(key) & mask, grave = SIZE_MAX;
    for (;; i = (i + 1) & mask) {
        if (m->state[i] == 0) return grave != SIZE_MAX ? grave : i;
        if (m->state[i] == 2) {
            if (grave == SIZE_MAX) grave = i;
        } else if (m->keys[i] == key) {
            return i;
        }
    }
}

static inline void map_free(Map *m) {
    free(m->keys), free(m->vals), free(m->state);
    *m = (Map){0};
}

static inline void map_resize_(Map *m, usize cap) {
    Map bigger = {xalloc(cap, sizeof(u64)), xalloc(cap, sizeof(i64)), xalloc(cap, 1), m->len, m->len, cap};
    for (usize i = 0; i < m->cap; i++) {
        if (m->state[i] != 1) continue;
        usize slot = map_slot_(&bigger, m->keys[i]);
        bigger.keys[slot] = m->keys[i], bigger.vals[slot] = m->vals[i], bigger.state[slot] = 1;
    }
    map_free(m);
    *m = bigger;
}

// Pointer to the value for `key`, or NULL if it is absent.
static inline i64 *map_find(const Map *m, u64 key) {
    if (m->cap == 0) return NULL;
    usize slot = map_slot_(m, key);
    return m->state[slot] == 1 ? &m->vals[slot] : NULL;
}

// Pointer to the value for `key`, inserting 0 first if it is absent.
// The pointer is only valid until the next insertion.
static inline i64 *map_ptr(Map *m, u64 key) {
    if ((m->filled + 1) * 4 > m->cap * 3) {
        // Double when at least half the slots hold live entries; otherwise rehashing at the
        // same size is enough, since it clears out the deleted slots.
        map_resize_(m, m->cap == 0 ? 16 : m->len * 2 >= m->cap ? m->cap * 2 : m->cap);
    }
    usize slot = map_slot_(m, key);
    if (m->state[slot] != 1) {
        m->filled += m->state[slot] == 0;
        m->keys[slot] = key, m->vals[slot] = 0, m->state[slot] = 1;
        m->len++;
    }
    return &m->vals[slot];
}

static inline void map_put(Map *m, u64 key, i64 value) {
    *map_ptr(m, key) = value;
}

static inline i64 map_get(const Map *m, u64 key, i64 fallback) {
    i64 *value = map_find(m, key);
    return value ? *value : fallback;
}

static inline bool map_has(const Map *m, u64 key) {
    return map_find(m, key) != NULL;
}

// True if `key` was present.
static inline bool map_del(Map *m, u64 key) {
    if (m->cap == 0) return false;
    usize slot = map_slot_(m, key);
    if (m->state[slot] != 1) return false;
    m->state[slot] = 2;
    m->len--;
    return true;
}

// True if `key` was not in the set before.
static inline bool set_add(Set *s, u64 key) {
    usize before = s->len;
    map_ptr(s, key);
    return s->len != before;
}

#define set_has map_has
#define set_del map_del
#define set_free map_free

// for each entry (in no particular order); do not insert or delete inside the loop.
// `break` and `continue` work as in a plain loop.
#define MAP_EACH(m, key, val) \
    for (usize key##_i = 0, key##_go = 1; key##_go && key##_i < (m)->cap; key##_i++) \
        if ((m)->state[key##_i] == 1) \
            for (u64 key = (m)->keys[key##_i], key##_once = (key##_go = 0, 1); key##_once; key##_once = 0) \
                for (i64 val = (m)->vals[key##_i]; key##_once; key##_once = 0, key##_go = 1)

// ---------------------------------------------------------------------------------------
// Heap: min-heap of (key, value) pairs, e.g. Dijkstra's (distance, node)
// ---------------------------------------------------------------------------------------
//
//   Heap heap = {0};
//   heap_push(&heap, 0, start);
//   while (heap.len) { HeapItem top = heap_pop(&heap); ... }
//
// For a max-heap, push negated keys.

typedef struct {
    i64 key, val;
} HeapItem;

typedef Vec(HeapItem) Heap;

static inline void heap_push(Heap *h, i64 key, i64 val) {
    vec_push(h, ((HeapItem){key, val}));
    usize i = h->len - 1;
    for (usize parent; i > 0 && h->data[parent = (i - 1) / 2].key > h->data[i].key; i = parent)
        SWAP(h->data[parent], h->data[i]);
}

static inline HeapItem heap_pop(Heap *h) {
    HeapItem top = h->data[0];
    h->data[0] = h->data[--h->len];
    for (usize i = 0;;) {
        usize left = 2 * i + 1, right = left + 1, least = i;
        if (left < h->len && h->data[left].key < h->data[least].key) least = left;
        if (right < h->len && h->data[right].key < h->data[least].key) least = right;
        if (least == i) break;
        SWAP(h->data[i], h->data[least]);
        i = least;
    }
    return top;
}

#define heap_free vec_free

// ---------------------------------------------------------------------------------------
// Deque: double-ended queue of i64 (use as a FIFO queue or a stack)
// ---------------------------------------------------------------------------------------

typedef struct {
    i64 *data;
    usize head, len, cap; // cap is a power of two
} Deque;

static inline void dq_grow_(Deque *q) {
    usize cap = q->cap ? q->cap * 2 : 16;
    i64 *data = xalloc(cap, sizeof *data);
    for (usize i = 0; i < q->len; i++) data[i] = q->data[(q->head + i) & (q->cap - 1)];
    free(q->data);
    q->data = data, q->head = 0, q->cap = cap;
}

static inline void dq_push_back(Deque *q, i64 x) {
    if (q->len == q->cap) dq_grow_(q);
    q->data[(q->head + q->len++) & (q->cap - 1)] = x;
}

static inline void dq_push_front(Deque *q, i64 x) {
    if (q->len == q->cap) dq_grow_(q);
    q->head = (q->head + q->cap - 1) & (q->cap - 1);
    q->data[q->head] = x;
    q->len++;
}

static inline i64 dq_pop_front(Deque *q) {
    i64 x = q->data[q->head];
    q->head = (q->head + 1) & (q->cap - 1);
    q->len--;
    return x;
}

static inline i64 dq_pop_back(Deque *q) {
    return q->data[(q->head + --q->len) & (q->cap - 1)];
}

// Element `i` counted from the front.
static inline i64 dq_at(const Deque *q, usize i) {
    return q->data[(q->head + i) & (q->cap - 1)];
}

static inline void dq_free(Deque *q) {
    free(q->data);
    *q = (Deque){0};
}

// ---------------------------------------------------------------------------------------
// Dsu: union-find over the elements 0..n
// ---------------------------------------------------------------------------------------

typedef struct {
    int *parent, *size;
    int n, sets;
} Dsu;

static inline Dsu dsu_new(int n) {
    Dsu d = {xalloc((usize)n, sizeof(int)), xalloc((usize)n, sizeof(int)), n, n};
    for (int i = 0; i < n; i++) d.parent[i] = i, d.size[i] = 1;
    return d;
}

static inline int dsu_find(Dsu *d, int x) {
    while (d->parent[x] != x) x = d->parent[x] = d->parent[d->parent[x]];
    return x;
}

// Merges the sets of `a` and `b`; false if they were already the same set.
static inline bool dsu_union(Dsu *d, int a, int b) {
    a = dsu_find(d, a), b = dsu_find(d, b);
    if (a == b) return false;
    if (d->size[a] < d->size[b]) SWAP(a, b);
    d->parent[b] = a, d->size[a] += d->size[b];
    d->sets--;
    return true;
}

// Number of elements in the set containing `x`.
static inline int dsu_size(Dsu *d, int x) {
    return d->size[dsu_find(d, x)];
}

static inline void dsu_free(Dsu *d) {
    free(d->parent), free(d->size);
    *d = (Dsu){0};
}

#endif

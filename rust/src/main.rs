//! Harness for the Rust solutions. Driven by the `aoc` CLI; not meant to be edited per day.
//!
//! usage: solutions <day> <part> <input-file>
//!   AOC_RESULT=<file>   write the answer and timings there instead of stdout
//!   AOC_BENCH=<secs>    re-run the solution for about that long and report statistics,
//!                       plus heap usage of a single (untimed) run
//!
//! Exit codes: 2 = bad usage / no such day, 3 = part hit a `todo!()`.

#![allow(unused_variables)]

use std::{
    alloc::{GlobalAlloc, Layout, System},
    env,
    fmt::Display,
    fs,
    hint::black_box,
    panic, process,
    sync::atomic::{AtomicBool, AtomicIsize, AtomicU64, Ordering::Relaxed},
    time::Instant,
};

include!(concat!(env!("OUT_DIR"), "/days.rs"));

/// Counts heap activity while `TRACKING` is on; otherwise a plain pass-through to the
/// system allocator, so timed runs only pay for one predictable branch per call.
struct Tracker;

static TRACKING: AtomicBool = AtomicBool::new(false);
static ALLOCS: AtomicU64 = AtomicU64::new(0);
static ALLOC_BYTES: AtomicU64 = AtomicU64::new(0);
static LIVE: AtomicIsize = AtomicIsize::new(0);
static PEAK: AtomicIsize = AtomicIsize::new(0);

fn track(allocated: usize, freed: usize) {
    if !TRACKING.load(Relaxed) {
        return;
    }
    if allocated > 0 {
        ALLOCS.fetch_add(1, Relaxed);
        ALLOC_BYTES.fetch_add(allocated as u64, Relaxed);
    }
    let delta = allocated as isize - freed as isize;
    PEAK.fetch_max(LIVE.fetch_add(delta, Relaxed) + delta, Relaxed);
}

unsafe impl GlobalAlloc for Tracker {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        track(layout.size(), 0);
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        track(layout.size(), 0);
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        track(0, layout.size());
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        track(new_size, layout.size());
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static GLOBAL: Tracker = Tracker;

/// Heap usage of one run: number of allocations, bytes requested in total, peak live bytes.
struct Heap {
    allocs: u64,
    bytes: u64,
    peak: u64,
}

struct Report {
    answer: String,
    heap: Option<Heap>,
    iters: u64,
    mean: f64,
    min: f64,
    max: f64,
    stddev: f64,
}

#[allow(dead_code)]
fn run<'a, A: Display, B: Display>(
    part: u8,
    input: &'a str,
    part1: impl Fn(&'a str) -> A,
    part2: impl Fn(&'a str) -> B,
) -> Report {
    if part == 1 { measure(input, part1) } else { measure(input, part2) }
}

#[allow(dead_code)]
fn measure<'a, T: Display>(input: &'a str, solve: impl Fn(&'a str) -> T) -> Report {
    let start = Instant::now();
    let answer = solve(black_box(input));
    let first = start.elapsed().as_nanos() as f64;
    let answer = answer.to_string();

    let Some(budget) = env::var("AOC_BENCH").ok().and_then(|s| s.parse::<f64>().ok()) else {
        return Report { answer, heap: None, iters: 1, mean: first, min: first, max: first, stddev: 0.0 };
    };

    // The first run above doubles as warm-up and is not part of the statistics.
    // Heap usage comes from one more untimed run, so tracking never skews the timings.
    TRACKING.store(true, Relaxed);
    black_box(solve(black_box(input)));
    TRACKING.store(false, Relaxed);
    let heap = Heap {
        allocs: ALLOCS.load(Relaxed),
        bytes: ALLOC_BYTES.load(Relaxed),
        peak: PEAK.load(Relaxed).max(0) as u64,
    };

    // Very fast solutions are timed in batches so each sample is well above the clock's resolution.
    let batch = ((50_000.0 / first.max(1.0)) as u64).clamp(1, 1_000_000);
    let (mut samples, mut mean, mut m2) = (0u64, 0.0f64, 0.0f64);
    let (mut min, mut max) = (f64::INFINITY, 0.0f64);
    let bench_start = Instant::now();
    while samples < 3 || bench_start.elapsed().as_secs_f64() < budget {
        let start = Instant::now();
        for _ in 0..batch {
            black_box(solve(black_box(input)));
        }
        let sample = start.elapsed().as_nanos() as f64 / batch as f64;

        samples += 1;
        let delta = sample - mean;
        mean += delta / samples as f64;
        m2 += delta * (sample - mean);
        min = min.min(sample);
        max = max.max(sample);
    }
    let iters = samples * batch;
    let stddev = (m2 / (samples - 1) as f64).sqrt();
    Report { answer, heap: Some(heap), iters, mean, min, max, stddev }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let day = args.get(1).and_then(|s| s.parse::<u8>().ok());
    let part = args.get(2).and_then(|s| s.parse::<u8>().ok()).filter(|p| matches!(p, 1 | 2));
    let (Some(day), Some(part), Some(path)) = (day, part, args.get(3)) else {
        eprintln!("usage: solutions <day> <part> <input-file>");
        process::exit(2);
    };

    let default_hook = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        if info.payload_as_str().is_some_and(|msg| msg.starts_with("not yet implemented")) {
            process::exit(3);
        }
        default_hook(info);
    }));

    let input = fs::read_to_string(path).unwrap_or_else(|err| {
        eprintln!("cannot read {path}: {err}");
        process::exit(2);
    });
    let Some(report) = dispatch(day, part, &input) else {
        eprintln!("no rust solution for day {day}");
        process::exit(2);
    };

    let Report { answer, heap, iters, mean, min, max, stddev } = report;
    let heap = heap.map_or(String::new(), |Heap { allocs, bytes, peak }| {
        format!("allocs={allocs}\nalloc_bytes={bytes}\npeak_bytes={peak}\n")
    });
    match env::var_os("AOC_RESULT") {
        Some(file) => fs::write(
            file,
            format!(
                "iters={iters}\nmean_ns={mean}\nmin_ns={min}\nmax_ns={max}\nstddev_ns={stddev}\n{heap}---\n{answer}"
            ),
        )
        .expect("cannot write result file"),
        None => println!("{answer}\n({mean} ns)"),
    }
}

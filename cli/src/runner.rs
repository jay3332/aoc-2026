//! Builds solution binaries and runs them through the harness protocol
//! (see `rust/src/main.rs` and `c/aoc.c`).

use crate::{Lang, root};
use anyhow::{Context, Result, bail};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{self, Command, Stdio},
    sync::{
        OnceLock,
        atomic::{AtomicU32, Ordering},
    },
    time::SystemTime,
};

/// A runnable solution: `program args.. <part> <input-file>`.
pub struct Bin {
    program: PathBuf,
    args: Vec<String>,
}

/// Timings in nanoseconds.
pub struct Stats {
    pub iters: u64,
    pub mean: f64,
    pub min: f64,
    pub max: f64,
    pub stddev: f64,
    /// Only measured when benchmarking.
    pub heap: Option<Heap>,
}

/// Heap usage of a single run.
pub struct Heap {
    pub allocs: u64,
    /// Bytes requested over the whole run.
    pub bytes: u64,
    /// Most bytes live at any one time.
    pub peak: u64,
}

pub enum Outcome {
    Done { answer: String, stats: Stats },
    Todo,
    Failed(String),
}

pub fn build(lang: Lang, day: u8, debug: bool) -> Result<Bin> {
    match lang {
        Lang::Rust => {
            // One binary holds every day, so build it at most once per invocation.
            static BUILT: OnceLock<Result<PathBuf, String>> = OnceLock::new();
            let program = BUILT
                .get_or_init(|| build_rust(debug).map_err(|err| format!("{err:#}")))
                .clone()
                .map_err(anyhow::Error::msg)?;
            Ok(Bin { program, args: vec![day.to_string()] })
        }
        Lang::C => Ok(Bin { program: build_c(day, debug)?, args: vec![] }),
    }
}

fn build_rust(debug: bool) -> Result<PathBuf> {
    let mut cmd = Command::new("cargo");
    cmd.current_dir(root())
        .args(["build", "-q", "-p", "solutions", "--message-format=json-render-diagnostics"])
        .stderr(Stdio::inherit());
    if !debug {
        cmd.arg("--release");
    }
    let output = cmd.output().context("cannot run cargo")?;
    if !output.status.success() {
        bail!("rust build failed");
    }

    // Ask cargo where the binary is rather than guessing the target directory.
    const KEY: &str = "\"executable\":\"";
    let stdout = String::from_utf8_lossy(&output.stdout);
    let start = stdout.rfind(KEY).context("cargo did not report an executable")? + KEY.len();
    let end = start + stdout[start..].find('"').context("malformed cargo output")?;
    Ok(PathBuf::from(stdout[start..end].replace("\\\\", "\\")))
}

fn build_c(day: u8, debug: bool) -> Result<PathBuf> {
    let dir = root().join("c");
    let source = Lang::C.source(day);
    let harness = dir.join("aoc.c");
    let out_dir = root().join("target/c").join(if debug { "debug" } else { "release" });
    let out = out_dir.join(format!("day{day:02}"));

    // Rebuild when the day, the harness or any header in c/ is newer than the binary.
    let mut deps = vec![source.clone(), harness.clone()];
    deps.extend(
        fs::read_dir(&dir)?
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "h")),
    );
    let mtime = |path: &Path| fs::metadata(path).and_then(|meta| meta.modified()).ok();
    let newest = deps.iter().filter_map(|dep| mtime(dep)).max().unwrap_or_else(SystemTime::now);
    if mtime(&out).is_some_and(|built| built > newest) {
        return Ok(out);
    }

    fs::create_dir_all(&out_dir)?;
    let mut cmd = Command::new(env::var("CC").unwrap_or_else(|_| "cc".into()));
    cmd.args(["-std=c23", "-Wall", "-Wextra", "-Wno-unused-parameter"]).arg("-I").arg(&dir);
    if debug {
        cmd.args(["-O0", "-g", "-fsanitize=address,undefined", "-fno-omit-frame-pointer"]);
    } else {
        cmd.args(["-O3", "-march=native"]);
    }
    cmd.arg(&harness).arg(&source).arg("-o").arg(&out).arg("-lm");
    if !cmd.status().context("cannot run the C compiler")?.success() {
        bail!("c build failed");
    }
    Ok(out)
}

impl Bin {
    /// Runs one part. With `bench`, the solution is repeated for about that many seconds
    /// and its own output is discarded.
    pub fn exec(&self, part: u8, input: &Path, bench: Option<f64>) -> Outcome {
        static COUNTER: AtomicU32 = AtomicU32::new(0);
        let result = env::temp_dir().join(format!(
            "aoc-{}-{}.result",
            process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));

        let mut cmd = Command::new(&self.program);
        cmd.args(&self.args).arg(part.to_string()).arg(input).env("AOC_RESULT", &result);
        match bench {
            Some(secs) => cmd.env("AOC_BENCH", secs.to_string()).stdout(Stdio::null()),
            None => cmd.env_remove("AOC_BENCH"),
        };

        let status = cmd.status();
        let report = fs::read_to_string(&result);
        let _ = fs::remove_file(&result);

        match status {
            Err(err) => Outcome::Failed(format!("cannot start: {err}")),
            Ok(status) if status.code() == Some(3) => Outcome::Todo,
            Ok(status) if !status.success() => Outcome::Failed(format!("crashed ({status})")),
            Ok(_) => report
                .ok()
                .and_then(|text| parse_report(&text))
                .unwrap_or_else(|| Outcome::Failed("harness produced no result".into())),
        }
    }
}

fn parse_report(text: &str) -> Option<Outcome> {
    let (header, answer) = text.split_once("\n---\n")?;
    let field = |key: &str| {
        header.lines().find_map(|line| line.strip_prefix(key)?.strip_prefix('=')?.parse::<f64>().ok())
    };
    Some(Outcome::Done {
        answer: answer.trim_end().to_string(),
        stats: Stats {
            iters: field("iters")? as u64,
            mean: field("mean_ns")?,
            min: field("min_ns")?,
            max: field("max_ns")?,
            stddev: field("stddev_ns")?,
            heap: field("allocs").map(|allocs| Heap {
                allocs: allocs as u64,
                bytes: field("alloc_bytes").unwrap_or(0.0) as u64,
                peak: field("peak_bytes").unwrap_or(0.0) as u64,
            }),
        },
    })
}

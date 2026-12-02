//! `aoc`: scaffold, fetch, run, test, benchmark and submit Advent of Code solutions.

mod runner;
mod web;

use anyhow::{Context, Result, bail};
use clap::{Args, Parser, Subcommand, ValueEnum};
use runner::{Outcome, Stats};
use std::{
    fmt::Display,
    fs,
    io::{self, IsTerminal, Write},
    path::{Path, PathBuf},
    process::ExitCode,
    sync::OnceLock,
    time::{SystemTime, UNIX_EPOCH},
};

pub const YEAR: u32 = 2026;

/// Repository root, fixed at compile time so the tool works from any directory.
pub fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Lang {
    Rust,
    C,
}

impl Lang {
    const ALL: [Lang; 2] = [Lang::Rust, Lang::C];

    fn name(self) -> &'static str {
        match self {
            Lang::Rust => "rust",
            Lang::C => "c",
        }
    }

    pub fn source(self, day: u8) -> PathBuf {
        match self {
            Lang::Rust => root().join(format!("rust/src/days/day{day:02}.rs")),
            Lang::C => root().join(format!("c/day{day:02}.c")),
        }
    }

    fn template(self) -> PathBuf {
        root().join("templates").join(match self {
            Lang::Rust => "day.rs",
            Lang::C => "day.c",
        })
    }
}

#[derive(Parser)]
#[command(name = "aoc", about = "Advent of Code 2026 workspace tool", version)]
struct Cli {
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Create solution files for a day from templates/ and fetch its input
    New {
        /// Day to create (default: today's puzzle)
        #[arg(value_parser = day_parser())]
        day: Option<u8>,
        /// Languages to create (default: all)
        #[arg(short, long, value_enum)]
        lang: Vec<Lang>,
    },
    /// Download a day's input, example and (once solved) accepted answers into data/
    Fetch {
        /// Day to fetch (default: the latest day with a solution)
        #[arg(value_parser = day_parser())]
        day: Option<u8>,
        /// Re-download the input and example even if they exist
        #[arg(short, long)]
        force: bool,
    },
    /// Run solutions and print their answers
    Run {
        #[command(flatten)]
        select: Select,
        #[command(flatten)]
        input: InputArg,
    },
    /// Check solutions against every input that has known answers (all days by default)
    Test {
        #[command(flatten)]
        select: Select,
    },
    /// Benchmark solutions: time statistics over repeated runs plus heap usage
    Bench {
        #[command(flatten)]
        select: Select,
        #[command(flatten)]
        input: InputArg,
        /// Seconds to spend measuring each part
        #[arg(short, long, default_value_t = 1.0)]
        time: f64,
    },
    /// Run a part on the real input and submit its answer
    Submit {
        #[command(flatten)]
        select: Select,
        /// Skip the confirmation prompt
        #[arg(short, long)]
        yes: bool,
    },
    /// Show which days exist, in which languages, and how many stars they have
    List,
}

#[derive(Args)]
struct Select {
    /// Day, 1-25 (default: the latest day with a solution)
    #[arg(value_parser = day_parser())]
    day: Option<u8>,
    /// Only this part
    #[arg(short, long, value_parser = clap::value_parser!(u8).range(1..=2))]
    part: Option<u8>,
    /// Only this language (repeatable; default: every language the day has)
    #[arg(short, long, value_enum)]
    lang: Vec<Lang>,
    /// Unoptimized build with debug assertions; for C also ASan and UBSan
    #[arg(long)]
    debug: bool,
}

#[derive(Args)]
struct InputArg {
    /// Use data/dayNN/<NAME>.txt instead of the real input; `-` reads the input from stdin
    #[arg(short, long, value_name = "NAME", default_value = "input")]
    input: String,
    /// Shorthand for --input example
    #[arg(short, long, conflicts_with = "input")]
    example: bool,
    /// Use TEXT itself as the input; `\n` and `\t` are turned into a newline and a tab
    #[arg(short = 'c', long, value_name = "TEXT", conflicts_with_all = ["input", "example"])]
    text: Option<String>,
}

/// An input to run on: a label for the output and the file holding it.
struct Input {
    label: String,
    path: PathBuf,
    /// Inline and stdin inputs live in a temporary file that is deleted afterwards.
    temporary: bool,
}

impl Input {
    fn named(day: u8, name: &str) -> Input {
        Input { label: name.into(), path: data_dir(day).join(format!("{name}.txt")), temporary: false }
    }

    fn temporary(label: &str, mut text: String) -> Result<Input> {
        // Real inputs end with a newline, so solutions may rely on it.
        if !text.ends_with('\n') {
            text.push('\n');
        }
        let path = std::env::temp_dir().join(format!("aoc-input-{}.txt", std::process::id()));
        fs::write(&path, text).with_context(|| format!("cannot write {}", path.display()))?;
        Ok(Input { label: label.into(), path, temporary: true })
    }
}

impl Drop for Input {
    fn drop(&mut self) {
        if self.temporary {
            let _ = fs::remove_file(&self.path);
        }
    }
}

impl InputArg {
    fn resolve(self, day: u8) -> Result<Input> {
        if let Some(text) = self.text {
            return Input::temporary("inline", text.replace("\\n", "\n").replace("\\t", "\t"));
        }
        if self.example {
            return Ok(Input::named(day, "example"));
        }
        if self.input == "-" {
            return Input::temporary("stdin", io::read_to_string(io::stdin()).context("cannot read stdin")?);
        }
        Ok(Input::named(day, &self.input))
    }
}

fn day_parser() -> impl clap::builder::TypedValueParser<Value = u8> {
    clap::value_parser!(u8).range(1..=25)
}

fn main() -> ExitCode {
    match run(Cli::parse().command) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(err) => {
            eprintln!("{} {err:#}", red("error:"));
            ExitCode::FAILURE
        }
    }
}

/// Returns whether everything that ran was fine (no crashes, no wrong answers).
fn run(command: Cmd) -> Result<bool> {
    match command {
        Cmd::New { day, lang } => {
            let day = day
                .or_else(today)
                .with_context(|| format!("no AoC {YEAR} puzzle unlocks today: pass a day, e.g. `aoc new 1`"))?;
            new(day, if lang.is_empty() { &Lang::ALL } else { &lang })?;
            Ok(true)
        }
        Cmd::Fetch { day, force } => {
            fetch(day.map_or_else(latest_day, Ok)?, force)?;
            Ok(true)
        }
        Cmd::Run { select, input } => {
            let day = select.day.map_or_else(latest_day, Ok)?;
            let tally = execute(day, &select, &[input.resolve(day)?], Mode::Run)?;
            Ok(tally.failed == 0)
        }
        Cmd::Bench { select, input, time } => {
            let day = select.day.map_or_else(latest_day, Ok)?;
            let tally = execute(day, &select, &[input.resolve(day)?], Mode::Bench(time))?;
            Ok(tally.failed == 0)
        }
        Cmd::Test { select } => test(&select),
        Cmd::Submit { select, yes } => submit(&select, yes),
        Cmd::List => {
            list();
            Ok(true)
        }
    }
}

// ---------------------------------------------------------------------------------------
// Days and data files
// ---------------------------------------------------------------------------------------

fn data_dir(day: u8) -> PathBuf {
    root().join(format!("data/day{day:02}"))
}

/// Days that have a solution in at least one language.
fn days() -> Vec<u8> {
    (1..=25).filter(|&day| Lang::ALL.iter().any(|lang| lang.source(day).exists())).collect()
}

fn latest_day() -> Result<u8> {
    days().last().copied().context("no solutions yet: start with `aoc new <day>`")
}

/// Today's puzzle, if the event is running. Puzzles unlock at midnight EST (UTC-5).
fn today() -> Option<u8> {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs() as i64 - 5 * 3600;
    // Days since the epoch to a civil date (Howard Hinnant's algorithm).
    let z = secs.div_euclid(86400) + 719_468;
    let (era, doe) = (z.div_euclid(146_097), z.rem_euclid(146_097));
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    (year == i64::from(YEAR) && month == 12 && day <= 25).then_some(day as u8)
}

/// Answer files hold part 1's answer on line 1 and part 2's on line 2;
/// an empty line or `-` means unknown.
type Answers = [Option<String>; 2];

fn read_answers(path: &Path) -> Answers {
    let text = fs::read_to_string(path).unwrap_or_default();
    let mut lines =
        text.lines().map(|line| Some(line.trim()).filter(|s| !s.is_empty() && *s != "-").map(String::from));
    [lines.next().flatten(), lines.next().flatten()]
}

fn write_answers(path: &Path, answers: &Answers) -> Result<()> {
    let [one, two] = answers.each_ref().map(|answer| answer.as_deref().unwrap_or("-"));
    fs::write(path, format!("{one}\n{two}\n")).with_context(|| format!("cannot write {}", path.display()))
}

fn rel(path: &Path) -> std::path::Display<'_> {
    path.strip_prefix(root()).unwrap_or(path).display()
}

// ---------------------------------------------------------------------------------------
// new / fetch / list
// ---------------------------------------------------------------------------------------

fn new(day: u8, langs: &[Lang]) -> Result<()> {
    for lang in langs {
        let path = lang.source(day);
        if path.exists() {
            println!("{} {} already exists", dim("·"), rel(&path));
            continue;
        }
        let template = lang.template();
        let content = fs::read_to_string(&template)
            .with_context(|| format!("cannot read template {}", template.display()))?
            .replace("{{day}}", &day.to_string())
            .replace("{{year}}", &YEAR.to_string());
        fs::create_dir_all(path.parent().unwrap())?;
        fs::write(&path, content)?;
        println!("{} created {}", green("+"), rel(&path));
    }
    // The solution files are useful on their own, so a failed download is not fatal.
    if let Err(err) = fetch(day, false) {
        eprintln!("{} {err:#} (retry with `aoc fetch {day}`)", yellow("warning:"));
    }
    Ok(())
}

fn fetch(day: u8, force: bool) -> Result<()> {
    let dir = data_dir(day);
    fs::create_dir_all(&dir)?;

    let input = dir.join("input.txt");
    if force || !input.exists() {
        fs::write(&input, web::input(day)?)?;
        println!("{} fetched {}", green("+"), rel(&input));
    } else {
        println!("{} {} already exists", dim("·"), rel(&input));
    }

    let puzzle = web::puzzle(day)?;
    if let Some(title) = &puzzle.title {
        println!("{}", bold(title));
    }

    let example = dir.join("example.txt");
    if let Some(text) = puzzle.example.filter(|_| force || !example.exists()) {
        fs::write(&example, text)?;
        println!("{} wrote {} {}", green("+"), rel(&example), dim("(first code block of the puzzle; check it)"));
    }

    // Guessed example answers only ever fill gaps; they never replace what is already there.
    let example_ans = dir.join("example.ans");
    let mut known = read_answers(&example_ans);
    let mut guessed = vec![];
    for (part, guess) in puzzle.example_answers.into_iter().enumerate() {
        if known[part].is_none() && guess.is_some() {
            guessed.push(format!("part {}: {}", part + 1, guess.as_deref().unwrap()));
            known[part] = guess;
        }
    }
    if !guessed.is_empty() {
        write_answers(&example_ans, &known)?;
        println!(
            "{} guessed example answers into {} {}",
            green("+"),
            rel(&example_ans),
            dim(format!("({}; check them)", guessed.join(", ")))
        );
    }

    let stars = puzzle.answers.iter().flatten().count();
    if stars > 0 {
        write_answers(&dir.join("input.ans"), &puzzle.answers)?;
        println!("{} saved {stars} accepted answer(s) to {}", green("+"), rel(&dir.join("input.ans")));
    }
    Ok(())
}

fn list() {
    let days = days();
    if days.is_empty() {
        println!("no solutions yet: start with `aoc new <day>`");
        return;
    }
    println!("{}", dim("day  rust  c   stars"));
    for day in days {
        let has = |lang: Lang| if lang.source(day).exists() { "✓" } else { "·" };
        let stars = read_answers(&data_dir(day).join("input.ans")).iter().flatten().count();
        println!("{day:>3}   {}    {}   {}", has(Lang::Rust), has(Lang::C), yellow("★".repeat(stars)));
    }
}

// ---------------------------------------------------------------------------------------
// run / test / bench
// ---------------------------------------------------------------------------------------

#[derive(Clone, Copy)]
enum Mode {
    /// Run every selected part and show its answer.
    Run,
    /// Only run parts whose expected answer is known.
    Test,
    /// Like `Run`, repeated for this many seconds.
    Bench(f64),
}

#[derive(Default)]
struct Tally {
    passed: u32,
    failed: u32,
}

fn langs_for(day: u8, chosen: &[Lang]) -> Result<Vec<Lang>> {
    if let Some(missing) = chosen.iter().find(|lang| !lang.source(day).exists()) {
        let name = missing.name();
        bail!("day {day} has no {name} solution: create it with `aoc new {day} -l {name}`");
    }
    let langs: Vec<Lang> = match chosen {
        [] => Lang::ALL.into_iter().filter(|lang| lang.source(day).exists()).collect(),
        _ => chosen.to_vec(),
    };
    if langs.is_empty() {
        bail!("day {day} has no solutions: create them with `aoc new {day}`");
    }
    Ok(langs)
}

/// Builds the selected languages for `day` and runs them on each input.
fn execute(day: u8, select: &Select, inputs: &[Input], mode: Mode) -> Result<Tally> {
    let langs = langs_for(day, &select.lang)?;
    let parts: &[u8] = match &select.part {
        Some(part) => std::slice::from_ref(part),
        None => &[1, 2],
    };
    if let Some(missing) = inputs.iter().find(|input| !input.path.exists()) {
        bail!("{} does not exist (`aoc fetch {day}` downloads the input and example)", rel(&missing.path));
    }

    let bins: Vec<_> = langs.iter().map(|&lang| (lang, runner::build(lang, day, select.debug))).collect();
    let bench = match mode {
        Mode::Bench(secs) => Some(secs),
        _ => None,
    };

    let mut tally = Tally::default();
    for Input { label, path, temporary } in inputs {
        println!("{} {}", bold(format!("Day {day}")), dim(format!("· {label}")));
        let expected = if *temporary { Answers::default() } else { read_answers(&path.with_extension("ans")) };

        for (lang, bin) in &bins {
            for &part in parts {
                let expected = expected[usize::from(part) - 1].as_deref();
                if matches!(mode, Mode::Test) && expected.is_none() {
                    continue;
                }
                let outcome = match bin {
                    Ok(bin) => bin.exec(part, path, bench),
                    Err(err) => Outcome::Failed(format!("{err:#}")),
                };
                report(*lang, part, &outcome, expected, &mut tally);
            }
        }
    }
    Ok(tally)
}

fn report(lang: Lang, part: u8, outcome: &Outcome, expected: Option<&str>, tally: &mut Tally) {
    let label = format!("  {:<4}  part {part}  ", lang.name());
    let (answer, stats) = match outcome {
        Outcome::Done { answer, stats } => (answer, stats),
        Outcome::Todo => return println!("{label}{}", dim("todo")),
        Outcome::Failed(why) => {
            tally.failed += 1;
            return println!("{label}{}", red(why));
        }
    };

    let verdict = match expected {
        None => String::new(),
        Some(expected) if expected == answer => {
            tally.passed += 1;
            green("✓")
        }
        Some(expected) => {
            tally.failed += 1;
            red(format!("✗ expected {expected}"))
        }
    };

    if answer.contains('\n') {
        println!("{label}{} {verdict}", dim(timing(stats)));
        for line in answer.lines() {
            println!("      {line}");
        }
    } else {
        let pad = " ".repeat(16usize.saturating_sub(answer.chars().count()));
        println!("{label}{}{pad}  {}  {verdict}", bold(answer), dim(timing(stats)));
    }
    if let Some(heap) = &stats.heap {
        let indent = " ".repeat(label.len() + 18);
        println!(
            "{indent}{}",
            dim(format!(
                "heap: {} peak, {} in {} allocation{}",
                bytes(heap.peak),
                bytes(heap.bytes),
                heap.allocs,
                if heap.allocs == 1 { "" } else { "s" }
            ))
        );
    }
}

fn timing(stats: &Stats) -> String {
    if stats.iters == 1 {
        return format!("{:>9}", duration(stats.mean));
    }
    format!(
        "{:>9} ± {}  ({} … {}, {} runs)",
        duration(stats.mean),
        duration(stats.stddev),
        duration(stats.min),
        duration(stats.max),
        stats.iters
    )
}

fn duration(ns: f64) -> String {
    match ns {
        ns if ns < 1e3 => format!("{ns:.0} ns"),
        ns if ns < 1e6 => format!("{:.2} µs", ns / 1e3),
        ns if ns < 1e9 => format!("{:.2} ms", ns / 1e6),
        ns => format!("{:.2} s", ns / 1e9),
    }
}

fn bytes(n: u64) -> String {
    match n as f64 {
        _ if n < 1024 => format!("{n} B"),
        f if f < 1024.0 * 1024.0 => format!("{:.1} KiB", f / 1024.0),
        f if f < 1024.0 * 1024.0 * 1024.0 => format!("{:.1} MiB", f / (1024.0 * 1024.0)),
        f => format!("{:.2} GiB", f / (1024.0 * 1024.0 * 1024.0)),
    }
}

fn test(select: &Select) -> Result<bool> {
    let days = match select.day {
        Some(day) => vec![day],
        None => days(),
    };
    if days.is_empty() {
        bail!("no solutions yet: start with `aoc new <day>`");
    }

    let mut total = Tally::default();
    for day in days {
        // Every data/dayNN/<name>.txt with at least one known answer; examples before the real input.
        let dir = data_dir(day);
        let mut inputs: Vec<String> = fs::read_dir(&dir)
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "txt"))
            .filter(|path| read_answers(&path.with_extension("ans")).iter().any(Option::is_some))
            .filter_map(|path| Some(path.file_stem()?.to_str()?.to_string()))
            .collect();
        inputs.sort_by_key(|name| (name == "input", name.clone()));

        if inputs.is_empty() {
            let hint = format!("· no known answers (add them to {}/<input>.ans)", rel(&dir));
            println!("{} {}", bold(format!("Day {day}")), dim(hint));
            continue;
        }
        let inputs: Vec<Input> = inputs.iter().map(|name| Input::named(day, name)).collect();
        let tally = execute(day, select, &inputs, Mode::Test)?;
        total.passed += tally.passed;
        total.failed += tally.failed;
    }

    let failed = match total.failed {
        0 => String::new(),
        n => format!(", {}", red(format!("{n} failed"))),
    };
    println!("\n{}{failed}", green(format!("{} passed", total.passed)));
    Ok(total.failed == 0)
}

// ---------------------------------------------------------------------------------------
// submit
// ---------------------------------------------------------------------------------------

fn submit(select: &Select, yes: bool) -> Result<bool> {
    let day = select.day.map_or_else(latest_day, Ok)?;
    let answers_path = data_dir(day).join("input.ans");
    let mut known = read_answers(&answers_path);

    let part = match select.part {
        Some(part) => part,
        None => match &known {
            [None, _] => 1,
            [Some(_), None] => 2,
            _ => bail!("day {day} already has both stars"),
        },
    };
    if let Some(answer) = &known[usize::from(part) - 1] {
        bail!("day {day} part {part} is already solved (answer: {answer})");
    }

    let input = data_dir(day).join("input.txt");
    if !input.exists() {
        bail!("{} does not exist: run `aoc fetch {day}` first", rel(&input));
    }
    let lang = langs_for(day, &select.lang)?[0];
    let answer = match runner::build(lang, day, select.debug)?.exec(part, &input, None) {
        Outcome::Done { answer, .. } => answer,
        Outcome::Todo => bail!("the {} solution for day {day} part {part} is still a todo", lang.name()),
        Outcome::Failed(why) => bail!("the {} solution {why}", lang.name()),
    };

    if !yes {
        print!("Submit {} for day {day} part {part}? [y/N] ", bold(&answer));
        io::stdout().flush()?;
        let mut reply = String::new();
        io::stdin().read_line(&mut reply)?;
        if !matches!(reply.trim(), "y" | "Y" | "yes") {
            println!("not submitted");
            return Ok(true);
        }
    }

    let (verdict, message) = web::submit(day, part, &answer)?;
    match verdict {
        web::Verdict::Correct => {
            known[usize::from(part) - 1] = Some(answer);
            fs::create_dir_all(data_dir(day))?;
            write_answers(&answers_path, &known)?;
            println!("{} {message}", green("★"));
            Ok(true)
        }
        web::Verdict::Wrong => {
            println!("{} {message}", red("✗"));
            Ok(false)
        }
        web::Verdict::Other => {
            println!("{} {message}", yellow("!"));
            Ok(false)
        }
    }
}

// ---------------------------------------------------------------------------------------
// Terminal styling
// ---------------------------------------------------------------------------------------

fn paint(code: &str, text: impl Display) -> String {
    static COLOR: OnceLock<bool> = OnceLock::new();
    let color = *COLOR.get_or_init(|| io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none());
    if color { format!("\x1b[{code}m{text}\x1b[0m") } else { text.to_string() }
}

fn bold(text: impl Display) -> String {
    paint("1", text)
}

fn dim(text: impl Display) -> String {
    paint("2", text)
}

fn red(text: impl Display) -> String {
    paint("31", text)
}

fn green(text: impl Display) -> String {
    paint("32", text)
}

fn yellow(text: impl Display) -> String {
    paint("33", text)
}

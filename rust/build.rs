//! Discovers `src/days/dayNN.rs` and generates the module list and dispatch table,
//! so adding or removing a day never needs any manual registration.

use std::{env, fmt::Write, fs, path::Path};

fn main() {
    let dir = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("src/days");
    println!("cargo::rerun-if-changed={}", dir.display());

    let mut days: Vec<u8> = fs::read_dir(&dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            let day: u8 = name.strip_prefix("day")?.strip_suffix(".rs")?.parse().ok()?;
            (name == format!("day{day:02}.rs")).then_some(day)
        })
        .collect();
    days.sort_unstable();

    let mut out = String::new();
    for day in &days {
        let path = dir.join(format!("day{day:02}.rs"));
        writeln!(out, "#[path = {path:?}]\nmod day{day:02};").unwrap();
    }
    out += "\nfn dispatch(day: u8, part: u8, input: &str) -> Option<Report> {\n    match day {\n";
    for day in &days {
        writeln!(out, "        {day} => Some(run(part, input, day{day:02}::part1, day{day:02}::part2)),").unwrap();
    }
    out += "        _ => None,\n    }\n}\n";

    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("days.rs"), out).unwrap();
}

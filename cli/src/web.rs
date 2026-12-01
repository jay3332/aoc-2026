//! Everything that talks to adventofcode.com.

use crate::{YEAR, root};
use anyhow::{Context, Result, bail};
use std::{env, fs};

/// Sent with every request. AoC asks automated tools to identify themselves; feel free to
/// put your repo URL or contact here.
const USER_AGENT: &str = "aoc-cli (personal puzzle helper)";

fn session() -> Result<String> {
    if let Ok(session) = env::var("AOC_SESSION") {
        return Ok(session);
    }
    let path = root().join(".env");
    fs::read_to_string(&path)
        .ok()
        .and_then(|text| {
            text.lines().find_map(|line| {
                let value = line.trim().strip_prefix("AOC_SESSION=")?;
                Some(value.trim_matches(['"', '\'']).to_string())
            })
        })
        .filter(|session| !session.is_empty())
        .with_context(|| format!("no session cookie: set AOC_SESSION in {}", path.display()))
}

fn send(request: ureq::Request, form: Option<&[(&str, &str)]>) -> Result<String> {
    let request = request
        .set("Cookie", &format!("session={}", session()?))
        .set("User-Agent", USER_AGENT);
    let response = match form {
        Some(form) => request.send_form(form),
        None => request.call(),
    };
    match response {
        Ok(response) => Ok(response.into_string()?),
        Err(ureq::Error::Status(404, _)) => bail!("not found (puzzle not unlocked yet?)"),
        Err(ureq::Error::Status(400 | 401 | 403 | 500, _)) => {
            bail!("adventofcode.com rejected the session cookie: update AOC_SESSION in .env")
        }
        Err(err) => Err(err).context("request to adventofcode.com failed"),
    }
}

pub fn input(day: u8) -> Result<String> {
    send(ureq::get(&format!("https://adventofcode.com/{YEAR}/day/{day}/input")), None)
}

pub struct Puzzle {
    pub title: Option<String>,
    /// First code block of the description, which is nearly always the example input.
    pub example: Option<String>,
    /// Per part: the last emphasised code snippet, which is usually the example's answer.
    pub example_answers: [Option<String>; 2],
    /// Per part: the accepted answer, once solved.
    pub answers: [Option<String>; 2],
}

pub fn puzzle(day: u8) -> Result<Puzzle> {
    let html = send(ureq::get(&format!("https://adventofcode.com/{YEAR}/day/{day}")), None)?;
    let articles: Vec<&str> = html
        .split("<article class=\"day-desc\">")
        .skip(1)
        .map(|rest| rest.split("</article>").next().unwrap_or(rest))
        .collect();

    let mut answers = html
        .split("Your puzzle answer was <code>")
        .skip(1)
        .filter_map(|rest| rest.split("</code>").next())
        .map(text);
    let mut guesses = articles.iter().map(|article| {
        let (open, close) = ("<code><em>", "</em></code>");
        let start = article.rfind(open)? + open.len();
        Some(text(&article[start..start + article[start..].find(close)?]))
    });

    Ok(Puzzle {
        title: articles.first().and_then(|a| between(a, "<h2>--- ", " ---</h2>")).map(text),
        example: articles.first().and_then(|a| between(a, "<pre><code>", "</code></pre>")).map(text),
        example_answers: [guesses.next().flatten(), guesses.next().flatten()],
        answers: [answers.next(), answers.next()],
    })
}

pub enum Verdict {
    Correct,
    Wrong,
    /// Rate limited, already solved, wrong level, ...
    Other,
}

/// Submits an answer; returns the verdict and the site's message.
pub fn submit(day: u8, part: u8, answer: &str) -> Result<(Verdict, String)> {
    let html = send(
        ureq::post(&format!("https://adventofcode.com/{YEAR}/day/{day}/answer")),
        Some(&[("level", &part.to_string()), ("answer", answer)]),
    )?;
    let message = between(&html, "<article>", "</article>").map(text).unwrap_or_else(|| text(&html));
    let message = message.split_whitespace().collect::<Vec<_>>().join(" ");
    let verdict = if message.contains("That's the right answer") {
        Verdict::Correct
    } else if message.contains("not the right answer") {
        Verdict::Wrong
    } else {
        Verdict::Other
    };
    Ok((verdict, message))
}

fn between<'a>(haystack: &'a str, open: &str, close: &str) -> Option<&'a str> {
    let start = haystack.find(open)? + open.len();
    Some(&haystack[start..start + haystack[start..].find(close)?])
}

/// Strips tags and decodes the few entities AoC uses.
fn text(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut in_tag = false;
    for ch in html.chars() {
        match ch {
            '<' => in_tag = true,
            '>' if in_tag => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

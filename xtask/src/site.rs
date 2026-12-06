//! What is taken from adventofcode.com: the input of a day and its title.
//!
//! Requests are made with `curl`, so the tool needs no network code of its own.

use std::io::Write;
use std::process::{Command, Stdio};

use crate::Result;
use crate::project::{Project, Puzzle};

const SITE: &str = "https://adventofcode.com";

/// Downloads the input of a day, unless it is already there.
pub fn download_input(project: &Project, puzzle: Puzzle) -> Result<()> {
    let file = project.input(puzzle);
    let name = project.shown(&file);
    if file.exists() {
        println!("{name} is already there");
        return Ok(());
    }
    let session_file = project.session();
    let session = std::fs::read_to_string(&session_file).map_err(|error| {
        let session_name = project.shown(&session_file);
        format!("cannot read the session id from {session_name}: {error}")
    })?;
    let session = session.trim();
    if session.is_empty() || !session.chars().all(|ch| ch.is_ascii_alphanumeric()) {
        return Err(format!(
            "{} does not hold a session id",
            project.shown(&session_file)
        )
        .into());
    }
    let url = format!("{SITE}/{}/day/{}/input", puzzle.year, puzzle.day);
    let input = fetch(&url, Some(session))?;
    if let Some(folder) = file.parent() {
        std::fs::create_dir_all(folder)?;
    }
    std::fs::write(&file, &input)?;
    println!("{name} downloaded, {} lines", input.lines().count());
    Ok(())
}

/// The title of a day as the site gives it: `Day 15: Chiton`.
pub fn title(puzzle: Puzzle) -> Result<String> {
    let page = fetch(&format!("{SITE}/{}/day/{}", puzzle.year, puzzle.day), None)?;
    title_in(&page).ok_or("the page has no title".into())
}

fn title_in(page: &str) -> Option<String> {
    let (_, rest) = page.split_once("<h2>--- ")?;
    let (title, _) = rest.split_once(" ---</h2>")?;
    let entities = [
        ("&apos;", "'"),
        ("&#39;", "'"),
        ("&quot;", "\""),
        ("&lt;", "<"),
        ("&gt;", ">"),
        ("&amp;", "&"),
    ];
    let title = entities
        .iter()
        .fold(title.to_string(), |title, (entity, text)| {
            title.replace(entity, text)
        });
    Some(title)
}

fn fetch(url: &str, session: Option<&str>) -> Result<String> {
    let mut curl = Command::new("curl");
    curl.args(["--silent", "--show-error", "--fail", "--location"])
        .args(["--max-time", "30", "--user-agent", "aoc-xtask"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    // the session id goes through the standard input, not to be seen in the process list
    curl.args(["--config", "-", url]);
    let mut child = curl
        .spawn()
        .map_err(|error| format!("cannot start curl: {error}"))?;
    let mut stdin = child.stdin.take().ok_or("curl has no standard input")?;
    if let Some(session) = session {
        writeln!(stdin, "cookie = \"session={session}\"")?;
    }
    // closing the standard input ends the config
    drop(stdin);
    let output = child.wait_with_output()?;
    if !output.status.success() {
        let problem = String::from_utf8_lossy(&output.stderr);
        return Err(format!("{url}: {}", problem.trim()).into());
    }
    Ok(String::from_utf8(output.stdout)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_of_a_page() {
        let page = "<main>\n<article class=\"day-desc\"><h2>--- Day 5: Doesn&apos;t He Have Intern-Elves For This? ---</h2><p>Santa";
        assert_eq!(
            title_in(page).unwrap(),
            "Day 5: Doesn't He Have Intern-Elves For This?"
        );
        assert_eq!(title_in("<h1>404 Not Found</h1>"), None);
    }
}

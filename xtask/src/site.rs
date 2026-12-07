//! What is taken from adventofcode.com: the input of a day and its title.
//!
//! Requests are made with `curl`, so the tool needs no network code of its own.

use std::io::Write;
use std::process::{Command, Stdio};

use crate::Result;
use crate::project::{Project, Puzzle};

const SITE: &str = "https://adventofcode.com";

const OK: u16 = 200;

/// Downloads the input of a day, unless it is already there.
pub fn download_input(project: &Project, puzzle: Puzzle) -> Result<()> {
    let file = project.input(puzzle);
    if file.exists() {
        println!("{} is already there", project.shown(&file));
        return Ok(());
    }
    keep_input(project, puzzle, &input(project, puzzle)?)
}

/// The input of a day, as the site gives it to the owner of the session id. Nothing is
/// written: an answer that is not the input is an error that says what to do.
pub fn input(project: &Project, puzzle: Puzzle) -> Result<String> {
    let session_file = project.session();
    let kept = project.shown(&session_file).to_string();
    let session = std::fs::read_to_string(&session_file)
        .map_err(|error| format!("cannot read the session id from {kept}: {error}"))?;
    let session = session.trim();
    if session.is_empty() || !session.chars().all(|ch| ch.is_ascii_alphanumeric()) {
        return Err(format!("{kept} does not hold a session id").into());
    }
    let url = format!("{SITE}/{}/day/{}/input", puzzle.year, puzzle.day);
    let answer = fetch(&url, Some(session))?;
    match answer.status {
        OK => Ok(answer.body),
        status => Err(refusal(status, puzzle, &kept).into()),
    }
}

/// Keeps a downloaded input in the file of the day.
pub fn keep_input(project: &Project, puzzle: Puzzle, input: &str) -> Result<()> {
    let file = project.input(puzzle);
    if let Some(folder) = file.parent() {
        std::fs::create_dir_all(folder)?;
    }
    std::fs::write(&file, input)?;
    let (name, lines) = (project.shown(&file), input.lines().count());
    println!("{name} downloaded, {lines} lines");
    Ok(())
}

/// Why the site gave no input, by the status of its answer.
///
/// Asked without a session id it answers 400 and asks to log in; given an id it does
/// not know it fails with 500; before a puzzle opens it answers 404.
fn refusal(status: u16, puzzle: Puzzle, session_file: &str) -> String {
    match status {
        400 | 500 => format!(
            "the site did not accept the session id kept in {session_file} (status {status}), \
             most likely it is outdated\n\
             log in on the site and save the new value of the `session` cookie in {session_file}"
        ),
        404 => format!("the site has no input for {puzzle}, the puzzle is not open yet"),
        _ => format!("the site answered with status {status} when asked for the input of {puzzle}"),
    }
}

/// The title of a day as the site gives it: `Day 15: Chiton`.
pub fn title(puzzle: Puzzle) -> Result<String> {
    let answer = fetch(&format!("{SITE}/{}/day/{}", puzzle.year, puzzle.day), None)?;
    if answer.status != OK {
        return Err(format!("the site answered with status {}", answer.status).into());
    }
    title_in(&answer.body).ok_or("the page has no title".into())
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

/// What the site answered: curl is not asked to judge it, so that the tool can say more
/// than "the request failed".
#[derive(Debug, PartialEq)]
struct Answer {
    status: u16,
    body: String,
}

impl Answer {
    /// Reads what curl printed: the body, then the status on a line of its own.
    fn read(printed: &str) -> Option<Self> {
        let (body, status) = printed.rsplit_once('\n')?;
        Some(Self {
            status: status.parse().ok()?,
            body: body.to_string(),
        })
    }
}

/// Asks the site. An error is a request that got no answer at all.
fn fetch(url: &str, session: Option<&str>) -> Result<Answer> {
    let mut curl = Command::new("curl");
    curl.args(["--silent", "--show-error", "--location"])
        .args(["--max-time", "30", "--user-agent", "aoc-xtask"])
        .args(["--write-out", "\n%{http_code}"])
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
    let printed = String::from_utf8(output.stdout)?;
    Answer::read(&printed).ok_or_else(|| format!("{url}: curl did not tell the status").into())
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

    #[test]
    fn status_does_not_get_into_the_input() {
        let answer = Answer::read("1\n2\n\n200").unwrap();
        assert_eq!(answer.status, 200);
        assert_eq!(answer.body, "1\n2\n");
        assert_eq!(Answer::read("no status"), None);
    }

    #[test]
    fn refused_session_is_told_apart_from_a_closed_puzzle() {
        let puzzle = Puzzle::parse("2021", "5").unwrap();
        for status in [400, 500] {
            assert!(
                refusal(status, puzzle, "etc/session").contains("session id kept in etc/session")
            );
        }
        let closed = refusal(404, puzzle, "etc/session");
        assert!(closed.contains("not open yet") && !closed.contains("session"));
    }
}

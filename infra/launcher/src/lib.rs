//! Launcher of a puzzle solution.
//!
//! A day is a program of its own; its `main` hands the day's functions over:
//!
//! ```ignore
//! fn main() -> ExitCode {
//!     launcher::run("Day 15: Chiton", parse, part1, part2)
//! }
//! ```
//!
//! The launcher reads the input file named in the program arguments, runs `parse` and
//! both parts, prints the answers with their timings and, when asked to, stores every
//! answer in a file. Where inputs and answers are kept is not its business.
//!
//! A part that has something to show besides its answer, or needs text from whoever
//! runs the day, takes the launcher's [`Context`] as a second parameter:
//!
//! ```ignore
//! fn part2(screen: &Screen, ctx: &mut Context) -> Result<NoAnswer> {
//!     ctx.show(screen);
//!     Ok(NoAnswer)
//! }
//! ```
#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

use std::borrow::Borrow;
use std::io;
use std::time::{Duration, Instant};

pub use std::process::ExitCode;

mod config;
mod context;
mod part;
mod session;

pub use context::Context;
pub use part::{NoAnswer, Part};

use config::Config;
use session::Session;

/// What `parse` and the parts return on failure: any error, or just a message
/// (`Err("no path".into())`).
pub type Error = Box<dyn std::error::Error + Send + Sync>;
pub type Result<T> = std::result::Result<T, Error>;

/// Exit code for wrong arguments and for an input file that cannot be read.
const EXIT_USAGE: u8 = 2;

/// Runs a day.
///
/// `parse` turns the input text into whatever the parts work with. The parts take it by
/// reference, either as is or in a borrowed form: `&[T]` for a parsed `Vec<T>`, `&str`
/// for a `String`. An answer is anything printable. See [`Part`] for the shapes a part
/// may have.
pub fn run<Input, View1, View2, Shape1, Shape2>(
    title: &str,
    parse: impl FnOnce(&str) -> Result<Input>,
    part1: impl Part<View1, Shape1>,
    part2: impl Part<View2, Shape2>,
) -> ExitCode
where
    Input: Borrow<View1> + Borrow<View2>,
    View1: ?Sized,
    View2: ?Sized,
{
    let config = match Config::from_args(std::env::args_os().skip(1)) {
        Ok(config) => config,
        Err(error) => {
            eprintln!("{error}\n{}", config::USAGE);
            return ExitCode::from(EXIT_USAGE);
        }
    };
    let text = match std::fs::read_to_string(&config.input) {
        Ok(text) => text,
        Err(error) => {
            eprintln!("cannot read {}: {error}", config.input.display());
            return ExitCode::from(EXIT_USAGE);
        }
    };
    let mut out = io::stdout();
    let mut session = Session::new(title, &config, &mut out);
    let (mut typed, mut shown) = (io::stdin().lock(), io::stdout());
    let mut ctx = Context::new(&mut typed, &mut shown);
    solve(&mut session, &mut ctx, &text, parse, part1, part2);
    if session.is_failed() {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

/// A `parse` for the days that work with the input text itself.
pub fn text(input: &str) -> Result<String> {
    Ok(input.to_string())
}

fn solve<Input, View1, View2, Shape1, Shape2>(
    session: &mut Session,
    ctx: &mut Context,
    text: &str,
    parse: impl FnOnce(&str) -> Result<Input>,
    part1: impl Part<View1, Shape1>,
    part2: impl Part<View2, Shape2>,
) where
    Input: Borrow<View1> + Borrow<View2>,
    View1: ?Sized,
    View2: ?Sized,
{
    let (parsed, time) = timed(|| parse(text));
    let Some(input) = session.parsed(parsed, time) else {
        return;
    };
    let (answer, time) = timed(|| part1.answer(input.borrow(), ctx));
    session.answered(1, answer, time);
    let (answer, time) = timed(|| part2.answer(input.borrow(), ctx));
    session.answered(2, answer, time);
}

fn timed<T>(f: impl FnOnce() -> T) -> (T, Duration) {
    let start = Instant::now();
    let result = f();
    (result, start.elapsed())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn numbers(input: &str) -> Result<Vec<u32>> {
        input.lines().map(|line| Ok(line.parse()?)).collect()
    }

    fn sum(numbers: &[u32]) -> Result<u32> {
        Ok(numbers.iter().sum())
    }

    // takes the parsed input as is, not as a slice
    #[allow(clippy::ptr_arg)]
    fn largest(numbers: &Vec<u32>) -> Result<u32> {
        numbers.iter().copied().max().ok_or("no numbers".into())
    }

    /// Shows every number increased by the typed one.
    fn increased(numbers: &[u32], ctx: &mut Context) -> Result<NoAnswer> {
        let increase: u32 = ctx.read_line()?.parse()?;
        for number in numbers {
            ctx.show(number + increase);
        }
        Ok(NoAnswer)
    }

    struct Outcome {
        printed: String,
        shown: String,
        stored: [Option<String>; 2],
        failed: bool,
    }

    /// Runs a day over numbers with answers stored in a fresh folder.
    fn solve_in_folder<View1: ?Sized, View2: ?Sized, Shape1, Shape2>(
        name: &str,
        text: &str,
        mut typed: &[u8],
        part1: impl Part<View1, Shape1>,
        part2: impl Part<View2, Shape2>,
    ) -> Outcome
    where
        Vec<u32>: Borrow<View1> + Borrow<View2>,
    {
        let folder = std::env::temp_dir().join(format!("launcher-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let answers = [folder.join("1"), folder.join("2")];
        let config = Config {
            input: PathBuf::new(),
            answers: answers.clone().map(Some),
        };
        let (mut printed, mut shown) = (Vec::new(), Vec::new());
        let mut session = Session::new("Day 1: Test", &config, &mut printed);
        let mut ctx = Context::new(&mut typed, &mut shown);
        solve(&mut session, &mut ctx, text, numbers, part1, part2);
        let failed = session.is_failed();
        let stored = answers.map(|path| std::fs::read_to_string(path).ok());
        std::fs::remove_dir_all(&folder).unwrap();
        Outcome {
            printed: String::from_utf8(printed).unwrap(),
            shown: String::from_utf8(shown).unwrap(),
            stored,
            failed,
        }
    }

    #[test]
    fn answers_are_printed_and_stored() {
        let outcome = solve_in_folder("ok", "1\n2\n3\n", b"", sum, largest);
        assert!(!outcome.failed);
        assert_eq!(
            outcome.stored,
            [Some("6\n".to_string()), Some("3\n".to_string())]
        );
        let lines = outcome.printed.lines().collect::<Vec<_>>();
        assert_eq!(lines[0], "Day 1: Test");
        assert!(lines[2].starts_with("  part 1") && lines[2].ends_with("  6"));
        assert!(lines[3].starts_with("  part 2") && lines[3].ends_with("  3"));
    }

    #[test]
    fn failed_part_does_not_stop_the_other() {
        let outcome = solve_in_folder("part", "", b"", sum, largest);
        assert!(outcome.failed);
        assert_eq!(outcome.stored, [Some("0\n".to_string()), None]);
    }

    #[test]
    fn failed_parse_runs_no_part() {
        let outcome = solve_in_folder("parse", "1\nx\n", b"", sum, largest);
        assert!(outcome.failed);
        assert_eq!(outcome.stored, [None, None]);
    }

    #[test]
    fn part_may_talk_through_the_context() {
        let outcome = solve_in_folder("context", "1\n2\n", b"10\n", sum, increased);
        assert!(!outcome.failed);
        assert_eq!(outcome.shown, "11\n12\n");
        // a part without an answer leaves nothing to compare
        assert_eq!(outcome.stored, [Some("3\n".to_string()), None]);
    }
}

//! The project tool, run as `cargo aoc`.
//!
//! It knows where everything is kept: finds the program and the input of a day, runs the
//! program, compares its answers with the accepted ones, creates new days. The day
//! programs and their launcher know none of this.
#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

#[cfg(target_os = "macos")]
mod clipboard;
mod create;
mod project;
mod runner;
mod settings;
mod site;

use std::process::ExitCode;

use project::{Profile, Project, Puzzle};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// What stands before the names of the tests to run.
const FILTER: &str = "-f";

/// What asks cargo to build in release mode. The tool passes it on, whatever the command.
const RELEASE: [&str; 2] = ["--release", "-r"];

const USAGE: &str = "usage: cargo aoc [COMMAND] [-r]

  run, r  [YEAR DAY]   run a day and compare its answers with the accepted ones (the default)
  test, t [YEAR DAY] [-f NAME...]
                       run the tests of a day, or only those with a NAME in their names
  save    [YEAR DAY]   keep the answers of the last run of a day as the accepted ones;
                       the day is run only if it has no answers yet
  input   [YEAR DAY]   download the input of a day
  new     [YEAR DAY]   create a day from the template, download its input, make it current;
                       without YEAR DAY it is the day after the current one
  check   [YEAR]       run all solved days, or those of a year, and compare the answers

Without YEAR DAY a command works with the current day, kept in xtask/aoc.toml.
-r or --release, wherever it stands, is passed on to cargo, which then builds in release
mode. Without it cargo builds for debugging, as it does by itself.";

/// What the help says about leaving an answer in the clipboard. Only macOS has it; on
/// other systems the help does not mention it.
#[cfg(target_os = "macos")]
const USAGE_OF_COPYING: &str = "

With `copy_answer = true` in the `[run]` section of xtask/aoc.toml, a run leaves the answer
of the last part that gave one in the clipboard, unless it is accepted already.";

#[cfg(not(target_os = "macos"))]
const USAGE_OF_COPYING: &str = "";

fn usage() -> String {
    format!("{USAGE}{USAGE_OF_COPYING}")
}

fn main() -> ExitCode {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    match execute(&args) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

/// Executes a command; `false` means it ran and found something wrong.
fn execute(args: &[String]) -> Result<bool> {
    let project = Project::locate();
    let (args, profile) = take_profile(args);
    let (command, args) = match args.split_first() {
        Some((command, args)) => (command.as_str(), args),
        None => ("run", args.as_slice()),
    };
    match command {
        "run" | "r" => runner::run(&project, chosen(&project, args)?, profile),
        "test" | "t" => {
            let (day, names) = day_and_tests(args)?;
            runner::test(&project, chosen(&project, day)?, profile, names)
        }
        "save" => runner::save(&project, chosen(&project, args)?, profile),
        "input" => site::download_input(&project, chosen(&project, args)?).map(|()| true),
        "new" => create::new_day(&project, args).map(|()| true),
        "check" => runner::check(&project, chosen_year(args)?, profile),
        "help" | "--help" | "-h" => {
            println!("{}", usage());
            Ok(true)
        }
        _ => Err(format!("unknown command `{command}`\n\n{}", usage()).into()),
    }
}

/// The day named in the arguments, or the current one.
fn chosen(project: &Project, args: &[String]) -> Result<Puzzle> {
    match args {
        [] => settings::current(project),
        [year, day] => Puzzle::parse(year, day),
        _ => Err(format!("expected YEAR DAY or nothing\n\n{}", usage()).into()),
    }
}

/// Splits the arguments of `test`: the day is named before `-f`, the tests to run after it.
fn day_and_tests(args: &[String]) -> Result<(&[String], &[String])> {
    let mut parts = args.splitn(2, |arg| arg == FILTER);
    let day = parts.next().unwrap_or_default();
    match parts.next() {
        None => Ok((day, &[])),
        Some([]) => {
            Err(format!("names of tests are expected after {FILTER}\n\n{}", usage()).into())
        }
        Some(names) => Ok((day, names)),
    }
}

fn chosen_year(args: &[String]) -> Result<Option<u16>> {
    match args {
        [] => Ok(None),
        [year] => Ok(Some(Puzzle::parse(year, "1")?.year)),
        _ => Err(format!("expected YEAR or nothing\n\n{}", usage()).into()),
    }
}

/// Takes the release flag out of the arguments, wherever it stands among them, and tells
/// how cargo is to build: for a release if the flag was there.
fn take_profile(args: &[String]) -> (Vec<String>, Profile) {
    let rest = args
        .iter()
        .filter(|arg| !RELEASE.contains(&arg.as_str()))
        .cloned()
        .collect::<Vec<_>>();
    let profile = if rest.len() < args.len() {
        Profile::Release
    } else {
        Profile::Debug
    };
    (rest, profile)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(words: &[&str]) -> Vec<String> {
        words.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn release_flag_is_taken_from_any_place() {
        for flag in ["--release", "-r"] {
            assert_eq!(take_profile(&args(&[flag])), (args(&[]), Profile::Release));
            assert_eq!(
                take_profile(&args(&["2017", flag, "5", "-f", "parse"])),
                (args(&["2017", "5", "-f", "parse"]), Profile::Release)
            );
            assert_eq!(
                take_profile(&args(&["-f", "parse", flag])),
                (args(&["-f", "parse"]), Profile::Release)
            );
        }
    }

    #[test]
    fn without_the_release_flag_the_build_is_for_debugging() {
        assert_eq!(take_profile(&args(&[])), (args(&[]), Profile::Debug));
        assert_eq!(
            take_profile(&args(&["2017", "5", "-f", "run"])),
            (args(&["2017", "5", "-f", "run"]), Profile::Debug)
        );
    }
}

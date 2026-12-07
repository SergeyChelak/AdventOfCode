//! The project tool, run as `cargo aoc`.
//!
//! It knows where everything is kept: finds the program and the input of a day, runs the
//! program, compares its answers with the accepted ones, creates new days. The day
//! programs and their launcher know none of this.
#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

mod create;
mod pointer;
mod project;
mod runner;
mod site;

use std::process::ExitCode;

use project::{Project, Puzzle};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// What stands before the names of the tests to run.
const FILTER: &str = "-f";

const USAGE: &str = "usage: cargo aoc [COMMAND]

  run, r  [YEAR DAY]   run a day and compare its answers with the accepted ones (the default)
  test, t [YEAR DAY] [-f NAME...]
                       run the tests of a day, or only those with a NAME in their names
  save    [YEAR DAY]   run a day and keep its answers as the accepted ones
  input   [YEAR DAY]   download the input of a day
  new     [YEAR DAY]   create a day from the template, download its input, make it current;
                       without YEAR DAY it is the day after the current one
  check   [YEAR]       run all solved days, or those of a year, and compare the answers

Without YEAR DAY a command works with the current day, kept in xtask/aoc.toml.";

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
    let (command, args) = match args.split_first() {
        Some((command, args)) => (command.as_str(), args),
        None => ("run", args),
    };
    match command {
        "run" | "r" => runner::run(&project, chosen(&project, args)?),
        "test" | "t" => {
            let (day, names) = day_and_tests(args)?;
            runner::test(&project, chosen(&project, day)?, names)
        }
        "save" => runner::save(&project, chosen(&project, args)?),
        "input" => site::download_input(&project, chosen(&project, args)?).map(|()| true),
        "new" => create::new_day(&project, args).map(|()| true),
        "check" => runner::check(&project, chosen_year(args)?),
        "help" | "--help" | "-h" => {
            println!("{USAGE}");
            Ok(true)
        }
        _ => Err(format!("unknown command `{command}`\n\n{USAGE}").into()),
    }
}

/// The day named in the arguments, or the current one.
fn chosen(project: &Project, args: &[String]) -> Result<Puzzle> {
    match args {
        [] => pointer::read(project),
        [year, day] => Puzzle::parse(year, day),
        _ => Err(format!("expected YEAR DAY or nothing\n\n{USAGE}").into()),
    }
}

/// Splits the arguments of `test`: the day is named before `-f`, the tests to run after it.
fn day_and_tests(args: &[String]) -> Result<(&[String], &[String])> {
    let mut parts = args.splitn(2, |arg| arg == FILTER);
    let day = parts.next().unwrap_or_default();
    match parts.next() {
        None => Ok((day, &[])),
        Some([]) => Err(format!("names of tests are expected after {FILTER}\n\n{USAGE}").into()),
        Some(names) => Ok((day, names)),
    }
}

fn chosen_year(args: &[String]) -> Result<Option<u16>> {
    match args {
        [] => Ok(None),
        [year] => Ok(Some(Puzzle::parse(year, "1")?.year)),
        _ => Err(format!("expected YEAR or nothing\n\n{USAGE}").into()),
    }
}

//! Running days: building the program, starting it with its files, judging the answers.

use std::fs::File;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::Result;
use crate::project::{Profile, Project, Puzzle};
#[cfg(target_os = "macos")]
use crate::{clipboard, settings};

const PARTS: [usize; 2] = [1, 2];

/// How long a day may run when all days are checked.
const TIME_LIMIT: Duration = Duration::from_secs(300);

/// Runs a day in the console and compares its answers with the accepted ones. On macOS,
/// if the settings ask for it, the answer that waits to be sent to the site is left in the
/// clipboard.
pub fn run(project: &Project, puzzle: Puzzle, profile: Profile) -> Result<bool> {
    // asked before the run: a setting that cannot be read must not cost the time of the run
    #[cfg(target_os = "macos")]
    let copies_answer = settings::copies_answer(project)?;
    build(project, &[puzzle.package()], Some(puzzle), profile)?;
    let mut passed = start(project, puzzle, profile, None)?.is_some_and(|code| code == 0);
    let verdicts = PARTS.map(|part| Verdict::of(project, puzzle, part));
    for (part, verdict) in PARTS.into_iter().zip(&verdicts) {
        match verdict {
            Verdict::Match => println!("part {part} matches the accepted answer"),
            Verdict::Differs { accepted, .. } => {
                println!(
                    "part {part} differs from the accepted answer{}",
                    block(accepted)
                );
            }
            Verdict::Missing | Verdict::New(_) | Verdict::Nothing => {}
        }
        passed &= !verdict.is_failure();
    }
    #[cfg(target_os = "macos")]
    {
        if copies_answer && let Some((part, answer)) = to_send(&verdicts) {
            match clipboard::copy(answer) {
                Ok(()) => println!("the answer of part {part} is in the clipboard"),
                Err(error) => {
                    println!("the answer of part {part} is not in the clipboard: {error}");
                }
            }
        }
    }
    Ok(passed)
}

/// Keeps the answers of a day as the accepted ones. They are those of its last run; the
/// day is run only if that run left none.
pub fn save(project: &Project, puzzle: Puzzle, profile: Profile) -> Result<bool> {
    let mut verdicts = PARTS.map(|part| Verdict::of(project, puzzle, part));
    let mut passed = true;
    if is_run_needed(&verdicts) {
        build(project, &[puzzle.package()], Some(puzzle), profile)?;
        passed = start(project, puzzle, profile, None)?.is_some_and(|code| code == 0);
        verdicts = PARTS.map(|part| Verdict::of(project, puzzle, part));
    } else {
        println!("{puzzle} is not run again: the answers of its last run are taken");
    }
    for (part, verdict) in PARTS.into_iter().zip(verdicts) {
        let file = project.accepted(puzzle, part);
        let name = project.shown(&file);
        match verdict {
            Verdict::Match => println!("part {part}: {name} already holds this answer"),
            Verdict::New(answer) => {
                store(&file, &answer)?;
                println!("part {part}: kept in {name}{}", block(&answer));
            }
            Verdict::Differs { produced, accepted } => {
                store(&file, &produced)?;
                println!("part {part}: {name} replaced{}", block(&produced));
                println!("it was{}", block(&accepted));
            }
            Verdict::Missing | Verdict::Nothing => println!("part {part}: no answer"),
        }
    }
    Ok(passed)
}

/// Runs the tests of a day: all of them, or those that have one of `names` in their
/// names. The names go to the test program as they are.
pub fn test(project: &Project, puzzle: Puzzle, profile: Profile, names: &[String]) -> Result<bool> {
    require_source(project, puzzle)?;
    let status = cargo()
        .current_dir(project.root())
        .args(test_arguments(puzzle, profile, names))
        .status()
        .map_err(|error| format!("cannot start cargo: {error}"))?;
    Ok(status.success())
}

/// What cargo is told to run the tests of a day.
fn test_arguments(puzzle: Puzzle, profile: Profile, names: &[String]) -> Vec<String> {
    let (package, program) = (puzzle.package(), puzzle.program());
    ["test", "-p", &package, "--bin", &program]
        .into_iter()
        .chain(profile.flag())
        .chain(["--"])
        .chain(names.iter().map(String::as_str))
        .map(String::from)
        .collect()
}

/// Runs every solved day, or those of one year, and compares the answers with the
/// accepted ones. One line per day; what a failed day printed is in its log.
pub fn check(project: &Project, year: Option<u16>, profile: Profile) -> Result<bool> {
    let puzzles = project.solved(year)?;
    if puzzles.is_empty() {
        return Err("no solved days found".into());
    }
    let mut packages = puzzles.iter().map(Puzzle::package).collect::<Vec<_>>();
    packages.dedup();
    build(project, &packages, None, profile)?;

    let mut failed = Vec::new();
    let begin = Instant::now();
    for puzzle in &puzzles {
        let start_time = Instant::now();
        let log = project.log(*puzzle);
        let state = match input_problem(project, *puzzle) {
            Some(problem) => problem,
            None => match start(project, *puzzle, profile, Some(&log))? {
                Some(0) => String::new(),
                Some(code) => format!("exit code {code}, see {}", project.shown(&log)),
                None => format!("stopped after {} s", TIME_LIMIT.as_secs()),
            },
        };
        let verdicts = PARTS.map(|part| Verdict::of(project, *puzzle, part));
        let labels = verdicts.each_ref().map(Verdict::label);
        println!(
            "{:<12} {:<7} {:<7} {:>6.1} s  {state}",
            puzzle.to_string(),
            labels[0],
            labels[1],
            start_time.elapsed().as_secs_f64()
        );
        if !state.is_empty() || verdicts.iter().any(Verdict::is_failure) {
            failed.push(*puzzle);
        }
    }
    println!(
        "\n{} days in {:.0} s, {} failed",
        puzzles.len(),
        begin.elapsed().as_secs_f64(),
        failed.len()
    );
    for puzzle in &failed {
        println!("  {puzzle}");
    }
    Ok(failed.is_empty())
}

/// The answer that waits to be sent to the site, with the number of its part: that of the
/// last part that gave one, unless it is accepted already. It has no line end after it.
#[cfg(target_os = "macos")]
fn to_send(verdicts: &[Verdict; 2]) -> Option<(usize, &str)> {
    let mut answered = PARTS.into_iter().zip(verdicts).rev();
    let (part, verdict) = answered.find(|(_, verdict)| verdict.has_answer())?;
    match verdict {
        Verdict::Differs { produced, .. } | Verdict::New(produced) => {
            Some((part, produced.trim_end()))
        }
        Verdict::Match | Verdict::Missing | Verdict::Nothing => None,
    }
}

/// Whether a day has to be run to have its answers: its last run left none.
fn is_run_needed(verdicts: &[Verdict; 2]) -> bool {
    !verdicts.iter().any(Verdict::has_answer)
}

/// How the answer a run produced relates to the accepted one.
enum Verdict {
    Match,
    Differs {
        produced: String,
        accepted: String,
    },
    /// An answer is accepted but the run produced none.
    Missing,
    /// Nothing is accepted yet; holds the produced answer.
    New(String),
    Nothing,
}

impl Verdict {
    fn of(project: &Project, puzzle: Puzzle, part: usize) -> Self {
        let produced = read(&project.produced(puzzle, part));
        let accepted = read(&project.accepted(puzzle, part));
        match (produced, accepted) {
            (Some(produced), Some(accepted)) if same(&produced, &accepted) => Self::Match,
            (Some(produced), Some(accepted)) => Self::Differs { produced, accepted },
            (None, Some(_)) => Self::Missing,
            (Some(produced), None) => Self::New(produced),
            (None, None) => Self::Nothing,
        }
    }

    /// Whether the run produced an answer.
    fn has_answer(&self) -> bool {
        !matches!(self, Self::Missing | Self::Nothing)
    }

    fn is_failure(&self) -> bool {
        matches!(self, Self::Differs { .. } | Self::Missing)
    }

    fn label(&self) -> &'static str {
        match self {
            Self::Match => "ok",
            Self::Differs { .. } => "WRONG",
            Self::Missing => "MISSING",
            Self::New(_) => "new",
            Self::Nothing => "-",
        }
    }
}

/// Answers are compared without the line ends a file may or may not have at its end.
fn same(first: &str, second: &str) -> bool {
    first.trim_end() == second.trim_end()
}

/// An answer for a message: after a colon, on lines of its own if it is a picture.
fn block(answer: &str) -> String {
    let answer = answer.trim_end();
    let gap = if answer.contains('\n') { '\n' } else { ' ' };
    format!(":{gap}{answer}")
}

fn read(file: &Path) -> Option<String> {
    std::fs::read_to_string(file).ok()
}

fn store(file: &Path, answer: &str) -> Result<()> {
    if let Some(folder) = file.parent() {
        std::fs::create_dir_all(folder)?;
    }
    std::fs::write(file, answer)
        .map_err(|error| format!("cannot write {}: {error}", file.display()).into())
}

/// A day can be worked with only when its program is there.
pub fn require_source(project: &Project, puzzle: Puzzle) -> Result<()> {
    let source = project.source(puzzle);
    if source.exists() {
        return Ok(());
    }
    let name = project.shown(&source);
    let (year, day) = (puzzle.year, puzzle.day);
    Err(format!(
        "{puzzle} is not solved: there is no {name}\ncreate it with `cargo aoc new {year} {day}`"
    )
    .into())
}

fn input_problem(project: &Project, puzzle: Puzzle) -> Option<String> {
    let input = project.input(puzzle);
    let (year, day) = (puzzle.year, puzzle.day);
    (!input.exists()).then(|| {
        let name = project.shown(&input);
        format!("there is no {name}, download it with `cargo aoc input {year} {day}`")
    })
}

fn cargo() -> Command {
    Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
}

/// Builds the programs of the packages, or of one day only.
fn build(
    project: &Project,
    packages: &[String],
    only: Option<Puzzle>,
    profile: Profile,
) -> Result<()> {
    if let Some(puzzle) = only {
        require_source(project, puzzle)?;
        if let Some(problem) = input_problem(project, puzzle) {
            return Err(problem.into());
        }
    }
    let status = cargo()
        .current_dir(project.root())
        .args(build_arguments(packages, only, profile))
        .status()
        .map_err(|error| format!("cannot start cargo: {error}"))?;
    if status.success() {
        Ok(())
    } else {
        Err("the build failed".into())
    }
}

/// What cargo is told to build the programs of the packages, or of one day only.
fn build_arguments(packages: &[String], only: Option<Puzzle>, profile: Profile) -> Vec<String> {
    let program = only.map(|puzzle| puzzle.program());
    let program = program.iter().flat_map(|program| ["--bin", program]);
    ["build", "--quiet"]
        .into_iter()
        .chain(profile.flag())
        .chain(packages.iter().flat_map(|package| ["-p", package]))
        .chain(program)
        .map(String::from)
        .collect()
}

/// Starts the program of a day and waits for it. It prints to the console, or to the
/// log file if one is given; then it is also stopped at the time limit, and what it asks
/// for comes from the day's file of typed text instead of the keyboard.
///
/// Gives the exit code; `None` if the program was stopped or killed.
fn start(
    project: &Project,
    puzzle: Puzzle,
    profile: Profile,
    log: Option<&Path>,
) -> Result<Option<i32>> {
    std::fs::create_dir_all(project.scratch())?;
    let mut command = Command::new(project.executable(puzzle, profile));
    command
        .current_dir(project.root())
        .arg(project.input(puzzle));
    for part in PARTS {
        let file = project.produced(puzzle, part);
        // an answer left by an earlier run must not pass for a new one
        let _ = std::fs::remove_file(&file);
        command.arg(format!("--answer-{part}")).arg(file);
    }
    if let Some(log) = log {
        let typed = match File::open(project.typed(puzzle)) {
            Ok(file) => Stdio::from(file),
            Err(_) => Stdio::null(),
        };
        let file = File::create(log)?;
        command.stdin(typed).stdout(file.try_clone()?).stderr(file);
    }
    let mut child = command
        .spawn()
        .map_err(|error| format!("cannot start the program of {puzzle}: {error}"))?;
    if log.is_none() {
        return Ok(child.wait()?.code());
    }
    let begin = Instant::now();
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(status.code());
        }
        if begin.elapsed() > TIME_LIMIT {
            child.kill()?;
            child.wait()?;
            return Ok(None);
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn day_is_built_in_release_mode_only_when_asked() {
        let puzzle = Puzzle { year: 2021, day: 5 };
        let packages = ["y2021".to_string()];
        assert_eq!(
            build_arguments(&packages, Some(puzzle), Profile::Debug),
            ["build", "--quiet", "-p", "y2021", "--bin", "2021-05"]
        );
        assert_eq!(
            build_arguments(&packages, Some(puzzle), Profile::Release),
            [
                "build",
                "--quiet",
                "--release",
                "-p",
                "y2021",
                "--bin",
                "2021-05"
            ]
        );
    }

    #[test]
    fn tests_are_built_in_release_mode_only_when_asked() {
        let puzzle = Puzzle { year: 2021, day: 5 };
        let names = ["parse".to_string()];
        assert_eq!(
            test_arguments(puzzle, Profile::Debug, &names),
            ["test", "-p", "y2021", "--bin", "2021-05", "--", "parse"]
        );
        assert_eq!(
            test_arguments(puzzle, Profile::Release, &names),
            [
                "test",
                "-p",
                "y2021",
                "--bin",
                "2021-05",
                "--release",
                "--",
                "parse"
            ]
        );
    }

    fn new(answer: &str) -> Verdict {
        Verdict::New(answer.to_string())
    }

    fn differs(produced: &str, accepted: &str) -> Verdict {
        Verdict::Differs {
            produced: produced.to_string(),
            accepted: accepted.to_string(),
        }
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn answer_of_the_last_part_that_gave_one_is_sent() {
        assert_eq!(to_send(&[new("40\n"), Verdict::Nothing]), Some((1, "40")));
        assert_eq!(to_send(&[new("40\n"), new("315\n")]), Some((2, "315")));
        assert_eq!(to_send(&[Verdict::Match, new("315\n")]), Some((2, "315")));
        assert_eq!(
            to_send(&[Verdict::Match, differs("316\n", "315\n")]),
            Some((2, "316"))
        );
        assert_eq!(
            to_send(&[new(" #..#\n .##.\n"), Verdict::Missing]),
            Some((1, " #..#\n .##."))
        );
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn accepted_answer_is_not_sent_again() {
        assert_eq!(to_send(&[Verdict::Match, Verdict::Match]), None);
        assert_eq!(to_send(&[Verdict::Match, Verdict::Nothing]), None);
        assert_eq!(to_send(&[new("40\n"), Verdict::Match]), None);
        assert_eq!(to_send(&[Verdict::Nothing, Verdict::Missing]), None);
    }

    #[test]
    fn day_is_run_for_its_answers_only_when_the_last_run_left_none() {
        assert!(!is_run_needed(&[new("40\n"), Verdict::Nothing]));
        assert!(!is_run_needed(&[Verdict::Match, Verdict::Missing]));
        assert!(!is_run_needed(&[
            Verdict::Nothing,
            differs("316\n", "315\n")
        ]));
        assert!(is_run_needed(&[Verdict::Nothing, Verdict::Nothing]));
        assert!(is_run_needed(&[Verdict::Missing, Verdict::Missing]));
    }

    #[test]
    fn line_end_does_not_make_answers_differ() {
        assert!(same("40\n", "40"));
        assert!(same("#..#\n.##.\n", "#..#\n.##."));
        assert!(!same("40", "41"));
        assert!(!same(" #.\n", "#.\n"));
    }
}

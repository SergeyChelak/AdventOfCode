//! Creating a day: its program from the template, its input, the current day.

use crate::project::{Project, Puzzle};
use crate::{Result, settings, site};

const DAY_TEMPLATE: &str = include_str!("../template/day.rs");
const TITLE_MARK: &str = "${TITLE}";

const YEAR_MANIFEST: &str = "[package]
name = \"${PACKAGE}\"
version = \"0.1.0\"
edition.workspace = true
publish = false

[dependencies]
launcher.workspace = true
";

/// Creates the day named in the arguments, or the one after the current day, and makes
/// it current. Nothing that exists is overwritten.
///
/// What comes from the site is asked for first: a day whose input cannot be downloaded
/// is not created, and nothing changes.
pub fn new_day(project: &Project, args: &[String]) -> Result<()> {
    let puzzle = match args {
        [] => next(settings::current(project)?)?,
        [year, day] => Puzzle::parse(year, day)?,
        _ => return Err("expected YEAR DAY or nothing".into()),
    };
    let source = project.source(puzzle);
    if source.exists() {
        return Err(format!("{} already exists", project.shown(&source)).into());
    }

    let input_file = project.input(puzzle);
    let input = if input_file.exists() {
        None
    } else {
        let input = site::input(project, puzzle)
            .map_err(|error| format!("{puzzle} is not created: {error}"))?;
        Some(input)
    };
    let title = site::title(puzzle).unwrap_or_else(|error| {
        println!("the title is not fetched ({error}), put it in by hand");
        format!("Day {}", puzzle.day)
    });

    let manifest = project.year_folder(puzzle.year).join("Cargo.toml");
    if let Some(folder) = source.parent() {
        std::fs::create_dir_all(folder)?;
    }
    if !manifest.exists() {
        std::fs::write(
            &manifest,
            YEAR_MANIFEST.replace("${PACKAGE}", &puzzle.package()),
        )?;
        println!("{} created", project.shown(&manifest));
    }

    std::fs::write(&source, day_source(&title))?;
    println!("{} created: {title}", project.shown(&source));
    match input {
        Some(input) => site::keep_input(project, puzzle, &input)?,
        None => println!("{} is already there", project.shown(&input_file)),
    }
    settings::set_current(project, puzzle)?;
    println!("the current day is {puzzle}");
    Ok(())
}

fn next(current: Puzzle) -> Result<Puzzle> {
    let day = (current.day + 1).to_string();
    Puzzle::parse(&current.year.to_string(), &day).map_err(|_| {
        format!("{current} is the last day of its year, name the year and the day").into()
    })
}

fn day_source(title: &str) -> String {
    let literal = title.replace('\\', "\\\\").replace('"', "\\\"");
    DAY_TEMPLATE.replace(TITLE_MARK, &literal)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_lands_in_the_template_as_a_string() {
        let source = day_source("Day 1: The \"Quoted\" One");
        assert!(
            source.contains(r#"launcher::run("Day 1: The \"Quoted\" One", parse, part1, part2)"#)
        );
        assert!(!source.contains(TITLE_MARK));
    }

    #[test]
    fn day_after_the_current_one() {
        let day = |day: &str| Puzzle::parse("2019", day).unwrap();
        assert_eq!(next(day("7")).unwrap(), day("8"));
        assert!(next(day("25")).is_err());
    }
}

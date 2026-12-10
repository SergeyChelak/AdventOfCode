//! What is kept in `xtask/aoc.toml`: the current day and the settings of the tool.
//!
//! The current day is the one the commands work with when no day is named. It is stored,
//! not computed: years are not solved in order.
//!
//! The file is edited by hand as well, so the tool changes a value where it stands: all
//! the rest of the file, comments included, stays as it was.

use std::io::ErrorKind;

use toml_edit::{DocumentMut, Item, TableLike};

use crate::Result;
use crate::project::{Project, Puzzle};

const PUZZLE: &str = "puzzle";
const YEAR: &str = "year";
const DAY: &str = "day";

#[cfg(target_os = "macos")]
const RUN: &str = "run";
#[cfg(target_os = "macos")]
const COPY_ANSWER: &str = "copy_answer";

pub fn current(project: &Project) -> Result<Puzzle> {
    read(project, current_in)
}

pub fn set_current(project: &Project, puzzle: Puzzle) -> Result<()> {
    let text = read(project, |text| with_current(text, puzzle))?;
    let file = project.settings();
    std::fs::write(&file, text)
        .map_err(|error| format!("cannot write {}: {error}", project.shown(&file)).into())
}

/// Whether a run is to leave its answer in the clipboard. Only macOS has it: on other
/// systems the setting is not read at all.
#[cfg(target_os = "macos")]
pub fn copies_answer(project: &Project) -> Result<bool> {
    read(project, copies_answer_in)
}

/// Reads a value from the text of the file; a file that is not there is an empty one.
fn read<T>(project: &Project, value: impl FnOnce(&str) -> Result<T>) -> Result<T> {
    let file = project.settings();
    let name = project.shown(&file);
    let text = match std::fs::read_to_string(&file) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => String::new(),
        Err(error) => return Err(format!("cannot read {name}: {error}").into()),
    };
    value(&text).map_err(|error| format!("{name}: {error}").into())
}

fn current_in(text: &str) -> Result<Puzzle> {
    let document = text.parse::<DocumentMut>()?;
    let section = document.get(PUZZLE).and_then(Item::as_table_like);
    let number = |key: &str| {
        let written = section.and_then(|section| section.get(key));
        let number = written.and_then(Item::as_integer);
        number.ok_or(format!("there is no number `{key}` in `[{PUZZLE}]`"))
    };
    Puzzle::parse(&number(YEAR)?.to_string(), &number(DAY)?.to_string())
}

/// The text of the file with another current day.
fn with_current(text: &str, puzzle: Puzzle) -> Result<String> {
    let mut document = text.parse::<DocumentMut>()?;
    let section = document.entry(PUZZLE).or_insert_with(toml_edit::table);
    let section = section
        .as_table_like_mut()
        .ok_or(format!("`{PUZZLE}` is not a table"))?;
    set(section, YEAR, puzzle.year.into());
    set(section, DAY, puzzle.day.into());
    Ok(document.to_string())
}

/// Changes a number where it stands, or adds it. What is written around a number that
/// was there, a comment after it included, stays.
fn set(section: &mut dyn TableLike, key: &str, number: i64) {
    match section.get_mut(key).and_then(Item::as_value_mut) {
        Some(written) => {
            let around = written.decor().clone();
            *written = number.into();
            *written.decor_mut() = around;
        }
        None => {
            section.insert(key, toml_edit::value(number));
        }
    }
}

#[cfg(target_os = "macos")]
fn copies_answer_in(text: &str) -> Result<bool> {
    let document = text.parse::<DocumentMut>()?;
    let section = document.get(RUN).and_then(Item::as_table_like);
    match section.and_then(|section| section.get(COPY_ANSWER)) {
        None => Ok(false),
        Some(written) => {
            let asked = written.as_bool();
            asked
                .ok_or_else(|| format!("`{COPY_ANSWER}` in `[{RUN}]` must be true or false").into())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(year: &str, day: &str) -> Puzzle {
        Puzzle::parse(year, day).unwrap()
    }

    #[test]
    fn current_day_is_read_from_a_hand_edited_file() {
        let text = "# what I am solving now\n[puzzle]\nday=3 # third\nyear = 2018\n";
        assert_eq!(current_in(text).unwrap(), day("2018", "3"));
        assert!(current_in("[puzzle]\nyear = 2018\n").is_err());
        assert!(current_in("[run]\ncopy_answer = true\n").is_err());
    }

    #[test]
    fn new_current_day_leaves_the_rest_of_the_file_as_it_was() {
        let text = "# what I am solving now\n[puzzle]\nyear = 2018\nday=3 # third\n\n\
                    [run]\ncopy_answer = true # for the site\nlimit = 10\n";
        let expected = "# what I am solving now\n[puzzle]\nyear = 2019\nday=7 # third\n\n\
                        [run]\ncopy_answer = true # for the site\nlimit = 10\n";
        assert_eq!(with_current(text, day("2019", "7")).unwrap(), expected);
    }

    #[test]
    fn current_day_is_added_to_a_file_that_has_none() {
        let written = with_current("[run]\ncopy_answer = true\n", day("2019", "7")).unwrap();
        assert_eq!(
            written,
            "[run]\ncopy_answer = true\n\n[puzzle]\nyear = 2019\nday = 7\n"
        );
        let created = with_current("", day("2019", "7")).unwrap();
        assert_eq!(created, "[puzzle]\nyear = 2019\nday = 7\n");
    }

    #[test]
    fn file_that_cannot_be_read_is_not_replaced() {
        assert!(with_current("[puzzle\nyear = 2018\n", day("2019", "7")).is_err());
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn answer_is_copied_only_when_the_file_asks_for_it() {
        assert!(copies_answer_in("[run]\ncopy_answer = true\n").unwrap());
        assert!(!copies_answer_in("[run]\ncopy_answer = false\n").unwrap());
        assert!(!copies_answer_in("[puzzle]\nyear = 2018\nday = 3\n").unwrap());
        assert!(!copies_answer_in("").unwrap());
        assert!(copies_answer_in("[run]\ncopy_answer = \"yes\"\n").is_err());
    }
}

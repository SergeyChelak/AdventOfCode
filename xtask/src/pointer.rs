//! The current day: the one the commands work with when no day is named.
//!
//! It is stored, not computed: years are not solved in order.

use crate::Result;
use crate::project::{Project, Puzzle};

pub fn read(project: &Project) -> Result<Puzzle> {
    let file = project.pointer();
    let text = std::fs::read_to_string(&file)
        .map_err(|error| format!("cannot read {}: {error}", project.shown(&file)))?;
    parse(&text).map_err(|error| format!("{}: {error}", project.shown(&file)).into())
}

pub fn write(project: &Project, puzzle: Puzzle) -> Result<()> {
    let file = project.pointer();
    std::fs::write(&file, format(puzzle))
        .map_err(|error| format!("cannot write {}: {error}", project.shown(&file)).into())
}

fn format(puzzle: Puzzle) -> String {
    format!("[puzzle]\nyear = {}\nday = {}\n", puzzle.year, puzzle.day)
}

/// Reads `year = N` and `day = N`; the file is ours, so nothing more of TOML is needed.
fn parse(text: &str) -> Result<Puzzle> {
    let value = |key: &str| {
        text.lines()
            .filter_map(|line| line.split('#').next()?.split_once('='))
            .find(|(name, _)| name.trim() == key)
            .map(|(_, value)| value.trim())
            .ok_or(format!("no `{key}`"))
    };
    Puzzle::parse(value("year")?, value("day")?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn written_pointer_is_read_back() {
        let puzzle = Puzzle::parse("2019", "7").unwrap();
        assert_eq!(parse(&format(puzzle)).unwrap(), puzzle);
    }

    #[test]
    fn hand_edited_pointer() {
        let text = "# what I am solving now\n[puzzle]\nday=3 # third\nyear = 2018\n";
        assert_eq!(parse(text).unwrap(), Puzzle::parse("2018", "3").unwrap());
        assert!(parse("[puzzle]\nyear = 2018\n").is_err());
    }
}

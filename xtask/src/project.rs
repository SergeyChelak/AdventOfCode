//! Where things are kept and how they are named.

use std::fmt;
use std::path::{Path, PathBuf};

use crate::Result;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Puzzle {
    pub year: u16,
    pub day: u8,
}

impl Puzzle {
    pub fn parse(year: &str, day: &str) -> Result<Self> {
        let puzzle = Self {
            year: year
                .parse()
                .map_err(|_| format!("`{year}` is not a year"))?,
            day: day.parse().map_err(|_| format!("`{day}` is not a day"))?,
        };
        if puzzle.year < 2015 || !(1..=25).contains(&puzzle.day) {
            return Err(format!("there is no puzzle for {puzzle}").into());
        }
        Ok(puzzle)
    }

    /// The cargo package of the year.
    pub fn package(&self) -> String {
        format!("y{}", self.year)
    }

    /// The program of the day. The year is a part of the name because cargo wants
    /// program names to be unique in the whole workspace.
    pub fn program(&self) -> String {
        format!("{}-{:02}", self.year, self.day)
    }

    fn from_program(name: &str) -> Option<Self> {
        let (year, day) = name.split_once('-')?;
        Self::parse(year, day).ok()
    }

    /// The name of the input and answer files of the day.
    fn file_name(&self) -> String {
        format!("aoc{}_{:02}", self.year, self.day)
    }
}

impl fmt::Display for Puzzle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} day {}", self.year, self.day)
    }
}

/// How cargo builds a program: for debugging, as it does when told nothing, or optimized
/// when asked for a release.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Profile {
    Debug,
    Release,
}

impl Profile {
    /// What tells cargo to build this way.
    pub fn flag(self) -> Option<&'static str> {
        match self {
            Self::Debug => None,
            Self::Release => Some("--release"),
        }
    }

    /// The folder cargo keeps the programs built this way in.
    fn folder(self) -> &'static str {
        match self {
            Self::Debug => "debug",
            Self::Release => "release",
        }
    }
}

pub struct Project {
    root: PathBuf,
}

impl Project {
    /// The tool is built from `<root>/xtask`, so it knows the root without looking for it.
    pub fn locate() -> Self {
        let xtask = Path::new(env!("CARGO_MANIFEST_DIR"));
        Self {
            root: xtask.parent().unwrap_or(xtask).to_path_buf(),
        }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// A path as it is shown to a person: relative to the root.
    pub fn shown<'a>(&self, path: &'a Path) -> std::path::Display<'a> {
        path.strip_prefix(&self.root).unwrap_or(path).display()
    }

    pub fn settings(&self) -> PathBuf {
        self.root.join("xtask/aoc.toml")
    }

    pub fn session(&self) -> PathBuf {
        self.root.join("etc/session")
    }

    pub fn year_folder(&self, year: u16) -> PathBuf {
        self.root.join(format!("years/y{year}"))
    }

    pub fn source(&self, puzzle: Puzzle) -> PathBuf {
        self.year_folder(puzzle.year)
            .join(format!("src/bin/{}.rs", puzzle.program()))
    }

    pub fn input(&self, puzzle: Puzzle) -> PathBuf {
        self.root.join("input").join(puzzle.file_name())
    }

    /// The accepted answer of a part.
    pub fn accepted(&self, puzzle: Puzzle, part: usize) -> PathBuf {
        self.root
            .join("output")
            .join(format!("{}_{part}", puzzle.file_name()))
    }

    /// What a person would type while the day runs, kept so that the day can be checked
    /// with nobody at the keyboard. Only a day that asks for text has such a file.
    pub fn typed(&self, puzzle: Puzzle) -> PathBuf {
        self.root.join("etc/typed").join(puzzle.file_name())
    }

    /// Where a run leaves the answer of a part, to be compared or kept.
    pub fn produced(&self, puzzle: Puzzle, part: usize) -> PathBuf {
        self.scratch()
            .join(format!("{}_{part}", puzzle.file_name()))
    }

    /// Where a run leaves what it printed when nobody is watching it.
    pub fn log(&self, puzzle: Puzzle) -> PathBuf {
        self.scratch().join(format!("{}.log", puzzle.file_name()))
    }

    pub fn scratch(&self) -> PathBuf {
        self.target().join("aoc")
    }

    pub fn executable(&self, puzzle: Puzzle, profile: Profile) -> PathBuf {
        let name = format!("{}{}", puzzle.program(), std::env::consts::EXE_SUFFIX);
        self.target().join(profile.folder()).join(name)
    }

    fn target(&self) -> PathBuf {
        match std::env::var_os("CARGO_TARGET_DIR") {
            Some(folder) => self.root.join(folder),
            None => self.root.join("target"),
        }
    }

    /// Every day that has a program, optionally of one year only, in order.
    pub fn solved(&self, year: Option<u16>) -> Result<Vec<Puzzle>> {
        let mut puzzles = Vec::new();
        let years = self.root.join("years");
        for package in read_folder(&years)? {
            for source in read_folder(&package.join("src/bin")).unwrap_or_default() {
                let name = source.file_stem().and_then(|name| name.to_str());
                let puzzle = name.and_then(Puzzle::from_program);
                puzzles.extend(puzzle.filter(|puzzle| year.is_none_or(|y| y == puzzle.year)));
            }
        }
        puzzles.sort();
        Ok(puzzles)
    }
}

fn read_folder(folder: &Path) -> Result<Vec<PathBuf>> {
    let entries = std::fs::read_dir(folder)
        .map_err(|error| format!("cannot read {}: {error}", folder.display()))?;
    Ok(entries.flatten().map(|entry| entry.path()).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_of_a_day() {
        let puzzle = Puzzle::parse("2021", "5").unwrap();
        assert_eq!(puzzle.package(), "y2021");
        assert_eq!(puzzle.program(), "2021-05");
        assert_eq!(Puzzle::from_program("2021-05"), Some(puzzle));
        let project = Project {
            root: PathBuf::from("/aoc"),
        };
        assert_eq!(project.input(puzzle), Path::new("/aoc/input/aoc2021_05"));
        assert_eq!(
            project.accepted(puzzle, 2),
            Path::new("/aoc/output/aoc2021_05_2")
        );
        assert_eq!(
            project.typed(puzzle),
            Path::new("/aoc/etc/typed/aoc2021_05")
        );
        assert_eq!(
            project.source(puzzle),
            Path::new("/aoc/years/y2021/src/bin/2021-05.rs")
        );
    }

    #[test]
    fn program_is_taken_from_where_its_profile_is_built() {
        let puzzle = Puzzle::parse("2021", "5").unwrap();
        let project = Project {
            root: PathBuf::from("/aoc"),
        };
        let debug = project.executable(puzzle, Profile::Debug);
        let release = project.executable(puzzle, Profile::Release);
        assert!(debug.parent().unwrap().ends_with("debug"));
        assert!(release.parent().unwrap().ends_with("release"));
        assert_eq!(debug.file_stem().unwrap(), "2021-05");
        assert_eq!(release.file_stem().unwrap(), "2021-05");
    }

    #[test]
    fn days_that_do_not_exist() {
        assert!(Puzzle::parse("2021", "26").is_err());
        assert!(Puzzle::parse("2021", "0").is_err());
        assert!(Puzzle::parse("2014", "1").is_err());
        assert!(Puzzle::parse("year", "1").is_err());
        assert_eq!(Puzzle::from_program("generator"), None);
    }
}

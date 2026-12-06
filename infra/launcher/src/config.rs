//! What a run is told through the program arguments.

use std::ffi::OsString;
use std::path::PathBuf;

use crate::Result;

pub const USAGE: &str = "usage: <program> <input file> [--answer-1 <file>] [--answer-2 <file>]

  <input file>         the puzzle input
  --answer-N <file>    store the answer of part N in the file";

#[derive(Debug, PartialEq)]
pub struct Config {
    pub input: PathBuf,
    /// Where to store the answer of each part.
    pub answers: [Option<PathBuf>; 2],
}

impl Config {
    pub fn from_args(args: impl IntoIterator<Item = OsString>) -> Result<Self> {
        let mut input = None;
        let mut answers = [None, None];
        let mut args = args.into_iter();
        while let Some(arg) = args.next() {
            let part = match arg.to_str() {
                Some("--answer-1") => 0,
                Some("--answer-2") => 1,
                Some(option) if option.starts_with('-') => {
                    return Err(format!("unknown option {option}").into());
                }
                _ if input.is_none() => {
                    input = Some(PathBuf::from(arg));
                    continue;
                }
                _ => return Err("more than one input file".into()),
            };
            let file = args.next().ok_or("an option without a file")?;
            answers[part] = Some(PathBuf::from(file));
        }
        Ok(Self {
            input: input.ok_or("no input file")?,
            answers,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Config> {
        Config::from_args(args.iter().map(OsString::from))
    }

    #[test]
    fn input_and_answers_in_any_order() {
        let config = parse(&["--answer-2", "b", "in.txt", "--answer-1", "a"]).unwrap();
        assert_eq!(config.input, PathBuf::from("in.txt"));
        assert_eq!(config.answers, [Some("a".into()), Some("b".into())]);
        assert_eq!(parse(&["in.txt"]).unwrap().answers, [None, None]);
    }

    #[test]
    fn wrong_arguments_are_rejected() {
        assert!(parse(&[]).is_err());
        assert!(parse(&["--answer-1", "a"]).is_err());
        assert!(parse(&["in.txt", "--answer-1"]).is_err());
        assert!(parse(&["in.txt", "--answer-3", "c"]).is_err());
        assert!(parse(&["in.txt", "other.txt"]).is_err());
    }
}

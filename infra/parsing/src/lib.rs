//! Helpers for reading the text of a puzzle input.
//!
//! Every helper says in its error which piece of the text it could not read; [`lines`] adds the number and
//! the text of the line and [`blocks`] the number of the block, so a day does not have to describe its own
//! errors. Nothing here is required:
//! a day may read its input by hand.

use std::fmt;
use std::str::FromStr;

pub type Result<T> = std::result::Result<T, Error>;

/// What could not be read, in words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error(String);

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

/// Reads a value from the text: a number, or anything else that can be parsed. Spaces around the value
/// are ignored.
pub fn value<T>(text: &str) -> Result<T>
where
    T: FromStr,
    T::Err: fmt::Display,
{
    let text = text.trim();
    text.parse().map_err(|reason| about(text, &reason))
}

/// Reads every line of the text as a value.
pub fn lines<T>(text: &str) -> Result<Vec<T>>
where
    T: FromStr,
    T::Err: fmt::Display,
{
    lines_with(text, str::parse)
}

/// Reads every line of the text with a function. Whatever error the function gives, the number and the
/// text of its line are added to it.
pub fn lines_with<'a, T, E: fmt::Display>(
    text: &'a str,
    mut read: impl FnMut(&'a str) -> std::result::Result<T, E>,
) -> Result<Vec<T>> {
    let read_line = |(index, line): (usize, &'a str)| {
        read(line).map_err(|reason| {
            let Error(message) = about(line, &reason);
            Error(format!("line {} {message}", index + 1))
        })
    };
    text.lines().enumerate().map(read_line).collect()
}

/// The parts of the text before and after the first delimiter.
pub fn pair(text: &str, delimiter: impl Delimiter) -> Result<(&str, &str)> {
    delimiter
        .split_once(text)
        .ok_or_else(|| about(text, &format_args!("there is no {delimiter:?}")))
}

/// The text between an opening and a closing delimiter that must stand at its ends, like brackets
/// or quotes: `enclosed("(left, right)", '(', ')')` is `left, right`. Spaces around the text are ignored.
pub fn enclosed(text: &str, open: impl Delimiter, close: impl Delimiter) -> Result<&str> {
    let text = text.trim();
    let rest = open
        .strip_prefix(text)
        .ok_or_else(|| about(text, &format_args!("there is no {open:?} at the start")))?;
    close
        .strip_suffix(rest)
        .ok_or_else(|| about(text, &format_args!("there is no {close:?} at the end")))
}

/// Reads the values of a list written with a delimiter between them, like `3,4,-5`. A list has at
/// least one value: an empty text is an error.
pub fn list<T>(text: &str, delimiter: impl Delimiter) -> Result<Vec<T>>
where
    T: FromStr,
    T::Err: fmt::Display,
{
    if text.trim().is_empty() {
        return Err(about(text, &"the list is empty"));
    }
    delimiter.split(text).map(value).collect()
}

/// Reads every word of the text as a value. Words stand apart by spaces, tabs or line ends, however
/// many of them, as the columns of `Time:   61   67` do. There is at least one word: a text without
/// words is an error.
pub fn words<T>(text: &str) -> Result<Vec<T>>
where
    T: FromStr,
    T::Err: fmt::Display,
{
    if text.trim().is_empty() {
        return Err(about(text, &"there are no words"));
    }
    text.split_whitespace().map(value).collect()
}

/// Reads all the whole numbers written in the text, in their order, whatever stands between them.
///
/// A minus is the sign of a number when a digit follows it and neither a digit nor a letter stands
/// before it: `x=-5..12` gives -5 and 12, while `2-4` gives 2 and 4.
pub fn numbers<T>(text: &str) -> Result<Vec<T>>
where
    T: FromStr,
    T::Err: fmt::Display,
{
    let bytes = text.as_bytes();
    let mut found = Vec::new();
    let mut end = 0;
    while let Some(first_digit) = (end..bytes.len()).find(|index| bytes[*index].is_ascii_digit()) {
        let is_signed = first_digit > end
            && bytes[first_digit - 1] == b'-'
            && !(first_digit >= 2 && bytes[first_digit - 2].is_ascii_alphanumeric());
        let start = first_digit - usize::from(is_signed);
        end = (first_digit..bytes.len())
            .find(|index| !bytes[*index].is_ascii_digit())
            .unwrap_or(bytes.len());
        found.push(value(&text[start..end])?);
    }
    Ok(found)
}

/// Reads the whole numbers written in the text when there must be exactly `N` of them, see [`numbers`]:
/// `let [x, y] = exact_numbers(text)?`.
pub fn exact_numbers<T, const N: usize>(text: &str) -> Result<[T; N]>
where
    T: FromStr,
    T::Err: fmt::Display,
{
    let found = numbers(text)?;
    <[T; N]>::try_from(found).map_err(|found| {
        let count = found.len();
        about(
            text,
            &format_args!("{N} numbers are expected, there are {count}"),
        )
    })
}

/// Reads every block of the text as a value. A block is the lines up to an empty line.
pub fn blocks<T>(text: &str) -> Result<Vec<T>>
where
    T: FromStr,
    T::Err: fmt::Display,
{
    blocks_with(text, str::parse)
}

/// Reads every block of the text with a function. A block is the lines up to an empty line. Whatever
/// error the function gives, the number of its block is added to it.
pub fn blocks_with<'a, T, E: fmt::Display>(
    text: &'a str,
    mut read: impl FnMut(&'a str) -> std::result::Result<T, E>,
) -> Result<Vec<T>> {
    let read_block = |(index, block): (usize, &'a str)| {
        read(block).map_err(|reason| Error(format!("block {}: {reason}", index + 1)))
    };
    split_blocks(text).enumerate().map(read_block).collect()
}

/// The blocks of the text when there must be exactly `N` of them, each for its own purpose:
/// `let [rules, updates] = sections(text)?`.
pub fn sections<const N: usize>(text: &str) -> Result<[&str; N]> {
    let found: Vec<&str> = split_blocks(text).collect();
    <[&str; N]>::try_from(found).map_err(|found| {
        let count = found.len();
        Error(format!(
            "{N} parts separated by empty lines are expected, there are {count}"
        ))
    })
}

fn split_blocks(text: &str) -> impl Iterator<Item = &str> {
    let blocks = text.split("\n\n").map(|block| block.trim_matches('\n'));
    blocks.filter(|block| !block.is_empty())
}

/// What can stand between the parts of a text: a character or a string.
pub trait Delimiter: Copy + fmt::Debug + sealed::Sealed {
    #[doc(hidden)]
    fn split_once(self, text: &str) -> Option<(&str, &str)>;

    #[doc(hidden)]
    fn split(self, text: &str) -> impl Iterator<Item = &str>;

    #[doc(hidden)]
    fn strip_prefix(self, text: &str) -> Option<&str>;

    #[doc(hidden)]
    fn strip_suffix(self, text: &str) -> Option<&str>;
}

impl Delimiter for char {
    fn split_once(self, text: &str) -> Option<(&str, &str)> {
        text.split_once(self)
    }

    fn split(self, text: &str) -> impl Iterator<Item = &str> {
        text.split(self)
    }

    fn strip_prefix(self, text: &str) -> Option<&str> {
        text.strip_prefix(self)
    }

    fn strip_suffix(self, text: &str) -> Option<&str> {
        text.strip_suffix(self)
    }
}

impl Delimiter for &str {
    fn split_once(self, text: &str) -> Option<(&str, &str)> {
        text.split_once(self)
    }

    fn split(self, text: &str) -> impl Iterator<Item = &str> {
        text.split(self)
    }

    fn strip_prefix(self, text: &str) -> Option<&str> {
        text.strip_prefix(self)
    }

    fn strip_suffix(self, text: &str) -> Option<&str> {
        text.strip_suffix(self)
    }
}

mod sealed {
    pub trait Sealed {}
    impl Sealed for char {}
    impl Sealed for &str {}
}

/// An error about a piece of the text. A reason that already begins with that piece is not given it twice.
fn about(text: &str, reason: &impl fmt::Display) -> Error {
    let text = shown(text);
    let reason = reason.to_string();
    let is_about_text = reason
        .strip_prefix(&text)
        .is_some_and(|rest| rest.starts_with(": "));
    if is_about_text {
        Error(reason)
    } else {
        Error(format!("{text}: {reason}"))
    }
}

/// The text as an error shows it: its first line, cut if it is long.
fn shown(text: &str) -> String {
    const LIMIT: usize = 60;
    let text = text.trim_end();
    let line = text.lines().next().unwrap_or("");
    let cut: String = line.chars().take(LIMIT).collect();
    if cut.len() < text.len() {
        format!("`{cut}…`")
    } else {
        format!("`{cut}`")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A word with an exclamation mark after it.
    #[derive(Debug)]
    struct Shout;

    impl FromStr for Shout {
        type Err = Error;

        fn from_str(text: &str) -> Result<Self> {
            pair(text, '!').map(|_| Shout)
        }
    }

    fn message<T>(result: Result<T>) -> String {
        result
            .err()
            .map(|error| error.to_string())
            .unwrap_or_default()
    }

    #[test]
    fn value_names_the_text_it_cannot_read() {
        assert_eq!(value(" 42 "), Ok(42));
        assert_eq!(
            message(value::<u8>("4x")),
            "`4x`: invalid digit found in string"
        );
        assert_eq!(
            message(value::<u8>("300")),
            "`300`: number too large to fit in target type"
        );
    }

    #[test]
    fn lines_say_which_line_is_wrong() {
        assert_eq!(lines("3\n-4\n5\n"), Ok(vec![3, -4, 5]));
        assert_eq!(
            message(lines::<i32>("3\nfour\n5")),
            "line 2 `four`: invalid digit found in string"
        );
    }

    #[test]
    fn line_error_keeps_the_piece_that_is_wrong() {
        let read = |line: &str| -> Result<(char, u32)> {
            let (name, amount) = pair(line, ' ')?;
            Ok((value(name)?, value(amount)?))
        };
        assert_eq!(lines_with("a 1\nb 2", read), Ok(vec![('a', 1), ('b', 2)]));
        assert_eq!(
            message(lines_with("a 1\nb two", read)),
            "line 2 `b two`: `two`: invalid digit found in string"
        );
        // a value that is read with helpers itself does not repeat the text either
        assert_eq!(message(value::<Shout>("hey")), "`hey`: there is no '!'");
        assert_eq!(
            message(lines_with("a 1\nb2", read)),
            "line 2 `b2`: there is no ' '"
        );
    }

    #[test]
    fn pair_splits_at_the_first_delimiter() {
        assert_eq!(pair("key: a: b", ": "), Ok(("key", "a: b")));
        assert_eq!(pair("a=b", '='), Ok(("a", "b")));
        assert_eq!(message(pair("12 34\n", '-')), "`12 34`: there is no '-'");
        assert_eq!(
            message(pair("rules\nmore rules", "\n\n")),
            "`rules…`: there is no \"\\n\\n\""
        );
    }

    #[test]
    fn enclosed_text_must_have_both_ends() {
        assert_eq!(enclosed("(AAA, BBB)", '(', ')'), Ok("AAA, BBB"));
        assert_eq!(enclosed(" \"a\" ", '"', '"'), Ok("a"));
        assert_eq!(enclosed("<<x>>", "<<", ">>"), Ok("x"));
        assert_eq!(
            message(enclosed("AAA, BBB)", '(', ')')),
            "`AAA, BBB)`: there is no '(' at the start"
        );
        assert_eq!(
            message(enclosed("(AAA, BBB", '(', ')')),
            "`(AAA, BBB`: there is no ')' at the end"
        );
        // one quote cannot be both the opening and the closing one
        assert!(enclosed("\"", '"', '"').is_err());
    }

    #[test]
    fn list_reads_every_value() {
        assert_eq!(list("3,4, -5", ','), Ok(vec![3, 4, -5]));
        assert_eq!(
            list::<String>("ab, cd", ", "),
            Ok(vec!["ab".to_string(), "cd".to_string()])
        );
        assert_eq!(message(list::<u8>("", ',')), "``: the list is empty");
        assert_eq!(
            message(list::<u8>("3,,5", ',')),
            "``: cannot parse integer from empty string"
        );
    }

    #[test]
    fn words_stand_apart_by_any_blank_space() {
        assert_eq!(words("3 4 -5"), Ok(vec![3, 4, -5]));
        assert_eq!(words("  61   67\t75 \n71\n"), Ok(vec![61, 67, 75, 71]));
        assert_eq!(
            words::<String>("aaa  bbb"),
            Ok(vec!["aaa".to_string(), "bbb".to_string()])
        );
        // a list with a space between its values does not read such columns
        assert!(list::<u8>("61   67", ' ').is_err());
    }

    #[test]
    fn words_name_the_one_they_cannot_read() {
        assert_eq!(
            message(words::<u8>("3 four 5")),
            "`four`: invalid digit found in string"
        );
        assert_eq!(message(words::<u8>(" \n")), "``: there are no words");
        assert_eq!(
            message(lines_with("1 2\n3  x", words::<u8>)),
            "line 2 `3  x`: `x`: invalid digit found in string"
        );
    }

    #[test]
    fn numbers_are_found_among_other_text() {
        assert_eq!(numbers("x=-5..12, y=7"), Ok(vec![-5, 12, 7]));
        assert_eq!(numbers("2-4,6-8"), Ok(vec![2, 4, 6, 8]));
        assert_eq!(numbers("move 3 from 1 to -2"), Ok(vec![3, 1, -2]));
        assert_eq!(numbers("p1-7 -8"), Ok(vec![1, 7, -8]));
        assert_eq!(numbers::<u8>("no numbers"), Ok(vec![]));
        assert_eq!(
            message(numbers::<u8>("a 7 b -1")),
            "`-1`: invalid digit found in string"
        );
    }

    #[test]
    fn exact_numbers_count_what_they_find() {
        assert_eq!(exact_numbers("2x3x4"), Ok([2, 3, 4]));
        assert_eq!(
            message(exact_numbers::<u8, 3>("2x3")),
            "`2x3`: 3 numbers are expected, there are 2"
        );
    }

    #[test]
    fn a_line_may_lend_its_pieces() {
        let named = lines_with("a 1\nb 2", |line| pair(line, ' '));
        assert_eq!(named, Ok(vec![("a", "1"), ("b", "2")]));
    }

    #[test]
    fn blocks_are_separated_by_empty_lines() {
        let text = "1\n2\n\n3\n\n\n4\n";
        assert_eq!(
            blocks_with(text, lines),
            Ok(vec![vec![1, 2], vec![3], vec![4]])
        );
        assert_eq!(
            message(blocks_with("1\n2\n\n3\nx", lines::<u8>)),
            "block 2: line 2 `x`: invalid digit found in string"
        );
    }

    #[test]
    fn sections_are_counted() {
        assert_eq!(sections("a\nb\n\nc\n"), Ok(["a\nb", "c"]));
        assert_eq!(
            message(sections::<2>("a\nb\nc")),
            "2 parts separated by empty lines are expected, there are 1"
        );
    }

    #[test]
    fn long_text_is_cut_in_an_error() {
        let long = "7".repeat(100);
        assert_eq!(
            message(value::<u8>(&long)),
            format!(
                "`{}…`: number too large to fit in target type",
                "7".repeat(60)
            )
        );
    }
}

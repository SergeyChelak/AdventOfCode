use algo::ArraySpin;
use launcher::{ExitCode, Result};

use std::str::FromStr;

fn main() -> ExitCode {
    launcher::run("Day 21: Scrambled Letters and Hash", parse, part1, part2)
}

/// The length of the passwords the parts scramble and unscramble.
const PASSWORD_LEN: usize = 8;

enum Operation {
    SwapPosition(usize, usize),    // swap position X with position Y
    SwapLetter(char, char),        // swap letter X with letter Y
    RotateLeft(usize),             // rotate left X steps
    RotateRight(usize),            // rotate right X steps
    RotateLetterPosition(char),    // rotate based on position of letter X
    ReversePosition(usize, usize), // reverse positions X through Y
    MovePosition(usize, usize),    // move position X to position Y
}

impl Operation {
    fn from_str(s: &str) -> Result<Self> {
        let unknown = || format!("unknown operation `{s}`");
        let tokens = s.split(' ').collect::<Vec<&str>>();
        if tokens.len() < 2 {
            return Err(unknown().into());
        }
        match (tokens[0], tokens[1]) {
            ("swap", "position") => Self::parse_swap_position(&tokens),
            ("swap", "letter") => Self::parse_swap_letter(&tokens),
            ("rotate", "left") => Self::parse_rotate_left(&tokens),
            ("rotate", "right") => Self::parse_rotate_right(&tokens),
            ("rotate", "based") => Self::parse_rotate_letter_position(&tokens),
            ("reverse", _) => Self::parse_reverse_position(&tokens),
            ("move", _) => Self::parse_move_position(&tokens),
            _ => Err(unknown().into()),
        }
    }

    fn parse_swap_position(tokens: &[&str]) -> Result<Self> {
        let x = argument::<usize>(tokens, 2)?;
        let y = argument::<usize>(tokens, 5)?;
        Ok(Self::SwapPosition(x, y))
    }

    fn parse_swap_letter(tokens: &[&str]) -> Result<Self> {
        let x = argument::<char>(tokens, 2)?;
        let y = argument::<char>(tokens, 5)?;
        Ok(Self::SwapLetter(x, y))
    }

    fn parse_rotate_left(tokens: &[&str]) -> Result<Self> {
        let x = argument::<usize>(tokens, 2)?;
        Ok(Self::RotateLeft(x))
    }

    fn parse_rotate_right(tokens: &[&str]) -> Result<Self> {
        let x = argument::<usize>(tokens, 2)?;
        Ok(Self::RotateRight(x))
    }

    fn parse_rotate_letter_position(tokens: &[&str]) -> Result<Self> {
        let x = argument::<char>(tokens, 6)?;
        Ok(Self::RotateLetterPosition(x))
    }

    fn parse_reverse_position(tokens: &[&str]) -> Result<Self> {
        let x = argument::<usize>(tokens, 2)?;
        let y = argument::<usize>(tokens, 4)?;
        Ok(Self::ReversePosition(x, y))
    }

    fn parse_move_position(tokens: &[&str]) -> Result<Self> {
        let x = argument::<usize>(tokens, 2)?;
        let y = argument::<usize>(tokens, 5)?;
        Ok(Self::MovePosition(x, y))
    }

    /// Whether the operation can be applied to a password of the given length made of
    /// ASCII letters: its positions are inside the password and its letters are ASCII too.
    fn is_applicable(&self, len: usize) -> bool {
        match self {
            Self::SwapPosition(x, y) | Self::MovePosition(x, y) => *x < len && *y < len,
            Self::ReversePosition(x, y) => x <= y && *y < len,
            Self::SwapLetter(x, y) => x.is_ascii() && y.is_ascii(),
            _ => true,
        }
    }

    fn scramble(&self, inp: &str) -> String {
        match self {
            Self::SwapPosition(x, y) => swap_position(inp, *x, *y),
            Self::SwapLetter(x, y) => swap_letter(inp, *x, *y),
            Self::RotateLeft(x) => rotate_left(inp, *x),
            Self::RotateRight(x) => rotate_right(inp, *x),
            Self::RotateLetterPosition(x) => rotate_letter_position(inp, *x),
            Self::ReversePosition(x, y) => reverse_position(inp, *x, *y),
            Self::MovePosition(x, y) => move_position(inp, *x, *y),
        }
    }

    fn unscramble(&self, inp: &str) -> String {
        match self {
            Self::SwapPosition(x, y) => swap_position(inp, *x, *y),
            Self::SwapLetter(x, y) => swap_letter(inp, *x, *y),
            Self::RotateLeft(x) => rotate_right(inp, *x),
            Self::RotateRight(x) => rotate_left(inp, *x),
            Self::RotateLetterPosition(x) => rotate_letter_position_inv(inp, *x),
            Self::ReversePosition(x, y) => reverse_position(inp, *x, *y),
            Self::MovePosition(x, y) => move_position(inp, *y, *x),
        }
    }
}

/// The argument of an operation written in its token with the given index.
fn argument<T: FromStr>(tokens: &[&str], index: usize) -> Result<T> {
    tokens
        .get(index)
        .and_then(|token| token.parse::<T>().ok())
        .ok_or_else(|| format!("unknown operation `{}`", tokens.join(" ")).into())
}

fn swap_position(inp: &str, x: usize, y: usize) -> String {
    let mut chars = inp.chars().collect::<Vec<char>>();
    chars.swap(x, y);
    chars.iter().collect::<String>()
}

fn swap_letter(inp: &str, x: char, y: char) -> String {
    let chars = inp.chars().collect::<Vec<char>>();
    chars
        .iter()
        .map(|&ch| {
            if ch == x {
                y
            } else if ch == y {
                x
            } else {
                ch
            }
        })
        .collect::<String>()
}

fn rotate_left(inp: &str, x: usize) -> String {
    let mut chars = inp.chars().collect::<Vec<char>>();
    chars.spin_left(x);
    chars.iter().collect::<String>()
}

fn rotate_right(inp: &str, x: usize) -> String {
    let mut chars = inp.chars().collect::<Vec<char>>();
    chars.spin_right(x);
    chars.iter().collect::<String>()
}

fn rotate_letter_position(inp: &str, x: char) -> String {
    if let Some(index) = inp.find(x) {
        let mut steps = index;
        if steps > 3 {
            steps += 1;
        }
        rotate_right(inp, steps + 1)
    } else {
        inp.to_string()
    }
}

// TODO: fix it
// This method is acceptable to pass the puzzle but it's incorrect in general case
fn rotate_letter_position_inv(inp: &str, x: char) -> String {
    if let Some(index) = inp.find(x) {
        let tab = [1, 1, 6, 2, 7, 3, 0, 4];
        rotate_left(inp, tab[index])
    } else {
        inp.to_string()
    }
}

fn reverse_position(inp: &str, x: usize, y: usize) -> String {
    let mut chars = inp.chars().collect::<Vec<char>>();
    let arr = &mut chars[x..=y];
    arr.reverse();
    chars.iter().collect::<String>()
}

fn move_position(inp: &str, x: usize, y: usize) -> String {
    let mut chars = inp.chars().collect::<Vec<char>>();
    let src = chars[x];
    if x > y {
        for i in (y + 1..=x).rev() {
            chars[i] = chars[i - 1];
        }
    } else {
        for i in x..y {
            chars[i] = chars[i + 1];
        }
    }
    chars[y] = src;
    chars.iter().collect::<String>()
}

fn parse(input: &str) -> Result<Vec<Operation>> {
    input
        .lines()
        .map(|s| {
            let op = Operation::from_str(s)?;
            if !op.is_applicable(PASSWORD_LEN) {
                return Err(format!(
                    "`{s}` cannot be applied to a password of {PASSWORD_LEN} letters"
                )
                .into());
            }
            Ok(op)
        })
        .collect()
}

fn part1(operations: &[Operation]) -> Result<String> {
    Ok(scramble(operations, "abcdefgh"))
}

fn part2(operations: &[Operation]) -> Result<String> {
    Ok(unscramble(operations, "fbgdceah"))
}

fn scramble(operations: &[Operation], input: &str) -> String {
    operations
        .iter()
        .fold(input.to_string(), |acc, v| v.scramble(&acc))
}

fn unscramble(operations: &[Operation], input: &str) -> String {
    operations
        .iter()
        .rev()
        .fold(input.to_string(), |acc, v| v.unscramble(&acc))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn op_swap_position() {
        assert_eq!(swap_position("abcde", 4, 0), "ebcda");
    }

    #[test]
    fn op_swap_letter() {
        assert_eq!(swap_letter("ebcda", 'd', 'b'), "edcba");
    }

    #[test]
    fn op_reverse_position() {
        assert_eq!(reverse_position("edcba", 0, 4), "abcde");
    }

    #[test]
    fn op_rotate_left() {
        assert_eq!(rotate_left("abcde", 1), "bcdea");
        assert_eq!(rotate_left("abcde", 2), "cdeab");
        assert_eq!(rotate_left("abcde", 3), "deabc");
    }

    #[test]
    fn op_rotate_right() {
        assert_eq!(rotate_right("1234567", 1), "7123456");
        assert_eq!(rotate_right("1234567", 2), "6712345");
        assert_eq!(rotate_right("1234567", 3), "5671234");
    }

    #[test]
    fn op_rotate_letter_position() {
        assert_eq!(rotate_letter_position("abdec", 'b'), "ecabd");
        assert_eq!(rotate_letter_position("ecabd", 'd'), "decab");
    }

    #[test]
    fn op_move_position() {
        assert_eq!(move_position("bcdea", 1, 4), "bdeac");
        assert_eq!(move_position("bdeac", 3, 0), "abdec");
    }
}

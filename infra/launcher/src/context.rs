//! What a part can do besides returning its answer.

use std::fmt::Display;
use std::io::{BufRead, Write};

use crate::Result;

/// The launcher as a part sees it: a way to show something to whoever runs the day and
/// to ask them for text.
///
/// The launcher connects it to the standard input and output of the program, so it is
/// the one who starts the program that decides whether the text comes from the keyboard
/// or from a file.
pub struct Context<'a> {
    input: &'a mut dyn BufRead,
    output: &'a mut dyn Write,
}

impl<'a> Context<'a> {
    /// A context with the given ends; a test may put prepared text in place of a person.
    pub fn new(input: &'a mut dyn BufRead, output: &'a mut dyn Write) -> Self {
        Self { input, output }
    }

    /// Shows something that is not the answer: a picture, a screen of a game.
    pub fn show(&mut self, what: impl Display) {
        // nobody is left to tell if the console is gone
        let _ = writeln!(self.output, "{what}");
        let _ = self.output.flush();
    }

    /// Waits for a line of text and gives it without its line end.
    pub fn read_line(&mut self) -> Result<String> {
        let mut line = String::new();
        if self.input.read_line(&mut line)? == 0 {
            return Err("there is no more text to read".into());
        }
        let text = line.trim_end_matches(['\n', '\r']).len();
        line.truncate(text);
        Ok(line)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_are_read_until_the_text_ends() {
        let mut typed = "north\r\ntake coin\n".as_bytes();
        let mut shown = Vec::new();
        let mut ctx = Context::new(&mut typed, &mut shown);
        assert_eq!(ctx.read_line().unwrap(), "north");
        assert_eq!(ctx.read_line().unwrap(), "take coin");
        assert!(ctx.read_line().is_err());
    }
}

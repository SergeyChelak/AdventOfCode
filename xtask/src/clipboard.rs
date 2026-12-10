//! The clipboard of the system, reached through the program the system has for it.
//!
//! Only macOS has it: the tool is built without this module on other systems.

use std::io::Write;
use std::process::{Command, Stdio};

use crate::Result;

/// What puts the text it is given into the clipboard.
const PROGRAM: &str = "pbcopy";

/// Puts the text into the clipboard, in place of what was there.
pub fn copy(text: &str) -> Result<()> {
    hand_over(Command::new(PROGRAM), text)
}

/// Starts a program and gives it the text through its standard input, as it is.
fn hand_over(mut program: Command, text: &str) -> Result<()> {
    let name = program.get_program().to_string_lossy().into_owned();
    let mut child = program
        .stdin(Stdio::piped())
        .spawn()
        .map_err(|error| format!("cannot start {name}: {error}"))?;
    let mut stdin = child
        .stdin
        .take()
        .ok_or("the program has no standard input")?;
    let written = stdin.write_all(text.as_bytes());
    // closing the standard input tells the program that the text has ended
    drop(stdin);
    let status = child.wait()?;
    if written.is_ok() && status.success() {
        Ok(())
    } else {
        Err(format!("{name} did not take the text").into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;

    #[test]
    fn program_gets_the_text_as_it_is() {
        let file = std::env::temp_dir().join(format!("xtask-clipboard-{}", std::process::id()));
        let mut program = Command::new("cat");
        program.stdout(File::create(&file).unwrap());
        hand_over(program, "#..#\n.##.").unwrap();
        let got = std::fs::read_to_string(&file).unwrap();
        std::fs::remove_file(&file).unwrap();
        assert_eq!(got, "#..#\n.##.");
    }

    #[test]
    fn program_that_is_not_there_is_named() {
        let problem = hand_over(Command::new("no-such-clipboard"), "40").unwrap_err();
        assert!(problem.to_string().contains("no-such-clipboard"));
    }

    #[test]
    fn program_that_fails_is_an_error() {
        assert!(hand_over(Command::new("false"), "40").is_err());
    }
}

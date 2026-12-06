//! One run of a day: reports what happens and stores the answers.

use std::io::Write;
use std::time::Duration;

use crate::Result;
use crate::config::Config;

pub struct Session<'a> {
    config: &'a Config,
    out: &'a mut dyn Write,
    failed: bool,
}

impl<'a> Session<'a> {
    pub fn new(title: &str, config: &'a Config, out: &'a mut dyn Write) -> Self {
        let mut session = Self {
            config,
            out,
            failed: false,
        };
        session.print(format_args!("{title}"));
        session
    }

    pub fn is_failed(&self) -> bool {
        self.failed
    }

    /// Reports the outcome of `parse`; gives the parsed input if there is one.
    pub fn parsed<T>(&mut self, parsed: Result<T>, time: Duration) -> Option<T> {
        match parsed {
            Ok(input) => {
                self.print(format_args!("  parse   {:>7}", human(time)));
                Some(input)
            }
            Err(error) => {
                self.fail(format_args!("parse: {error}"));
                None
            }
        }
    }

    /// Reports the outcome of a part and stores its answer. An empty answer means the
    /// part has nothing to compare, so nothing is stored.
    pub fn answered(&mut self, part: usize, answer: Result<String>, time: Duration) {
        let answer = match answer {
            Ok(answer) => answer,
            Err(error) => return self.fail(format_args!("part {part}: {error}")),
        };
        if answer.is_empty() {
            return self.print(format_args!("  part {part}  {:>7}  -", human(time)));
        }
        // an answer of several lines (a picture) starts on a line of its own
        let gap = if answer.contains('\n') { "\n" } else { "  " };
        self.print(format_args!(
            "  part {part}  {:>7}{gap}{answer}",
            human(time)
        ));
        let Some(file) = self.config.answers.get(part - 1).and_then(Option::as_ref) else {
            return;
        };
        if let Err(error) = std::fs::write(file, format!("{answer}\n")) {
            self.fail(format_args!("cannot write {}: {error}", file.display()));
        }
    }

    fn print(&mut self, line: std::fmt::Arguments) {
        // nobody is left to tell if the console is gone
        let _ = writeln!(self.out, "{line}");
    }

    fn fail(&mut self, problem: std::fmt::Arguments) {
        self.failed = true;
        eprintln!("{problem}");
    }
}

fn human(time: Duration) -> String {
    match time.as_micros() {
        micros if micros < 1_000 => format!("{micros} µs"),
        micros if micros < 10_000_000 => format!("{} ms", micros / 1_000),
        _ => format!("{:.1} s", time.as_secs_f64()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_is_shown_in_fitting_units() {
        assert_eq!(human(Duration::from_micros(215)), "215 µs");
        assert_eq!(human(Duration::from_micros(35_400)), "35 ms");
        assert_eq!(human(Duration::from_millis(12_340)), "12.3 s");
    }
}

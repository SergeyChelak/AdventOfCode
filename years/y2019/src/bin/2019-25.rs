use launcher::{Context, ExitCode, NoAnswer, Result};
use y2019::intcode_computer::{ExecutionStatus, Int, IntcodeComputer, Memory, parse_program};

fn main() -> ExitCode {
    launcher::run("Day 25: Cryostasis", parse, part1, part2)
}

fn parse(input: &str) -> Result<Memory> {
    Ok(parse_program(input))
}

fn part1(program: &[Int], ctx: &mut Context) -> Result<u64> {
    let mut computer = IntcodeComputer::with_memory(program);
    loop {
        let status = computer.run();
        match status {
            ExecutionStatus::Halted => break,
            ExecutionStatus::WaitForInput => {
                let output = computer.sink_outputs_as_string();
                ctx.show(output);
                // Wait for user input
                let input = ctx.read_line()?;
                computer.push_input_str(input.trim());
                computer.push_input(10);
            }
            ExecutionStatus::WrongInstruction { .. } => {
                return Err(format!("unexpected execution status: {status:?}").into());
            }
        }
    }
    let output = computer.sink_outputs_as_string();
    ctx.show(&output);
    password(&output).ok_or("the game ended without a password".into())
}

/// The last day of the year has one part.
fn part2(_: &[Int]) -> Result<NoAnswer> {
    Ok(NoAnswer)
}

/// The number in the last words of the game:
/// "... by typing 12345 on the keypad at the main airlock."
fn password(text: &str) -> Option<u64> {
    text.split(|ch: char| !ch.is_ascii_digit())
        .find(|digits| !digits.is_empty())?
        .parse()
        .ok()
}

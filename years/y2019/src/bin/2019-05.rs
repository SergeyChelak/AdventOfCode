use launcher::{ExitCode, Result};
use y2019::intcode_computer::{self, Int, IntcodeComputer};

fn main() -> ExitCode {
    launcher::run(
        "Day 5: Sunny with a Chance of Asteroids",
        parse,
        part1,
        part2,
    )
}

fn parse(input: &str) -> Result<intcode_computer::Memory> {
    Ok(intcode_computer::parse_program(input))
}

fn part1(program: &[Int]) -> Result<Int> {
    let mut computer = IntcodeComputer::new(program, 1);
    computer.run();
    computer.pop_output().ok_or("output is empty".into())
}

fn part2(program: &[Int]) -> Result<Int> {
    let mut computer = IntcodeComputer::new(program, 5);
    computer.run();
    computer.pop_output().ok_or("output is empty".into())
}

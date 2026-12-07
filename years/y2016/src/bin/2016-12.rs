use launcher::{ExitCode, Result};
use y2016::assembunny_vm::Machine;

fn main() -> ExitCode {
    launcher::run("Day 12: Leonardo's Monorail", parse, part1, part2)
}

fn parse(input: &str) -> Result<Vec<String>> {
    Ok(input.lines().map(str::to_string).collect())
}

fn part1(program: &[String]) -> Result<i32> {
    let mut machine = Machine::with_lines(program)?;
    machine.run();
    Ok(machine.reg_a())
}

fn part2(program: &[String]) -> Result<i32> {
    let mut machine = Machine::with_lines(program)?;
    machine.set_reg_c(1);
    machine.run();
    Ok(machine.reg_a())
}

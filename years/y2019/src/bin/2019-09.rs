use launcher::{ExitCode, Result};
use y2019::intcode_computer::{ExecutionStatus, Int, IntcodeComputer, Memory, parse_program};

fn main() -> ExitCode {
    launcher::run("Day 9: Sensor Boost", parse, part1, part2)
}

fn parse(input: &str) -> Result<Memory> {
    Ok(parse_program(input))
}

fn calculate(program: &[Int], input: Int) -> Result<Int> {
    let mut computer = IntcodeComputer::with_size(10 * 1024);
    computer.load_program(program);
    computer.push_input(input);
    let status = computer.run();
    if !matches!(status, ExecutionStatus::Halted) {
        return Err(format!("unexpected execution status: {status:?}").into());
    }
    computer.pop_output().ok_or("output is empty".into())
}

fn part1(program: &[Int]) -> Result<Int> {
    calculate(program, 1)
}

fn part2(program: &[Int]) -> Result<Int> {
    calculate(program, 2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn execution_1_test() {
        let program = [
            109, 1, 204, -1, 1001, 100, 1, 100, 1008, 100, 16, 101, 1006, 101, 0, 99,
        ];
        let output = run_program(&program);
        assert_eq!(output, program);
    }

    #[test]
    fn execution_2_test() {
        let program = [1102, 34915192, 34915192, 7, 4, 7, 99, 0];
        let output = run_program(&program)
            .pop()
            .expect("Empty output")
            .to_string();
        assert_eq!(output.len(), 16);
    }

    fn run_program(program: &[Int]) -> Vec<Int> {
        let mut comp = IntcodeComputer::with_size(10 * 1024);
        comp.load_program(program);
        let status = comp.run();
        assert!(matches!(status, ExecutionStatus::Halted));
        comp.sink_outputs()
    }
}

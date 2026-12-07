use launcher::{ExitCode, NoAnswer, Result};
use y2016::assembunny_vm::Machine;

fn main() -> ExitCode {
    launcher::run("Day 25: Clock Signal", parse, part1, part2)
}

fn parse(input: &str) -> Result<Vec<String>> {
    Ok(input.lines().map(str::to_string).collect())
}

fn part1(program: &[String]) -> Result<i32> {
    let mut machine = Machine::with_lines(program)?;
    let size = 10;
    let mut reg_a = 0;
    'outer: loop {
        machine.set_reg_a(reg_a);
        while machine.is_running() {
            machine.do_step();
            let buf = machine.get_output_buf();
            let len = buf.len();
            if len > 0 {
                let last_idx = buf.len() - 1;
                if last_idx % 2 != buf[last_idx] as usize {
                    break;
                }
                if last_idx + 1 == size {
                    break 'outer;
                }
            }
        }
        reg_a += 1;
        machine.reset();
    }
    Ok(reg_a)
}

/// The last day of the year has one part.
fn part2(_: &[String]) -> Result<NoAnswer> {
    Ok(NoAnswer)
}

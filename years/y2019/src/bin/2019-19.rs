use launcher::{ExitCode, Result};
use y2019::intcode_computer::{ExecutionStatus, Int, IntcodeComputer, Memory, parse_program};

fn main() -> ExitCode {
    launcher::run("Day 19: Tractor Beam", parse, part1, part2)
}

fn parse(input: &str) -> Result<Memory> {
    Ok(parse_program(input))
}

fn part1(program: &[Int]) -> Result<usize> {
    let mut computer = IntcodeComputer::with_memory(program);
    let mut count = 0;
    for y in 0..50 {
        for x in 0..50 {
            computer.push_input(x);
            computer.push_input(y);
            let status = computer.run();
            if status != ExecutionStatus::Halted {
                return Err(format!("unexpected execution status: {status:?}").into());
            }
            count += (computer.pop_output().ok_or("output is empty")? > 0) as usize;
            computer.reset();
        }
    }
    Ok(count)
}

fn part2(program: &[Int]) -> Result<Int> {
    let mut computer = IntcodeComputer::with_memory(program);
    let mut row = 200;
    let mut offset = 0;
    let target_dim = 100;
    loop {
        // correct offset
        loop {
            computer.reset();
            computer.push_input(offset);
            computer.push_input(row);
            let status = computer.run();
            if status != ExecutionStatus::Halted {
                return Err(format!("unexpected execution status: {status:?}").into());
            }
            let val = computer.pop_output().ok_or("output is empty")?;
            if val > 0 {
                break;
            }
            offset += 1;
        }
        let mut found = true;
        let top = row - target_dim + 1;
        let right = offset + target_dim - 1;
        for (x, y) in [
            // check if left height is enough
            (offset, top),
            // check if bottom width is enough
            (right, row),
            // check if right height is enough
            (right, top),
        ] {
            computer.reset();
            computer.push_input(x);
            computer.push_input(y);
            let status = computer.run();
            if status != ExecutionStatus::Halted {
                return Err(format!("unexpected execution status: {status:?}").into());
            }
            let val = computer.pop_output().ok_or("output is empty")?;
            if val == 0 {
                found = false;
                break;
            }
        }
        if !found {
            row += 1;
            continue;
        }
        break Ok(offset * 10000 + top);
    }
}

use algo::PermutationIterator;
use launcher::{ExitCode, Result};
use y2019::intcode_computer::{self, ExecutionStatus, Int, IntcodeComputer};

fn main() -> ExitCode {
    launcher::run("Day 7: Amplification Circuit", parse, part1, part2)
}

fn parse(input: &str) -> Result<intcode_computer::Memory> {
    Ok(intcode_computer::parse_program(input))
}

fn thruster_output(program: &[Int], phases: &[Int]) -> Result<Int> {
    let amplifier_output = |input: Int, phase: Int| -> Option<Int> {
        let mut computer = IntcodeComputer::with_memory(program);
        computer.push_input(phase);
        computer.push_input(input);
        computer.run();
        computer.pop_output()
    };
    let mut value = 0;
    for phase in phases {
        value = amplifier_output(value, *phase).ok_or("empty output in 'thruster_output'")?;
    }
    Ok(value)
}

fn thruster_feedback_output(program: &[Int], phases: &[Int]) -> Result<Int> {
    let mut computers = phases
        .iter()
        .map(|phase| {
            let mut computer = IntcodeComputer::with_memory(program);
            computer.push_input(*phase);
            computer
        })
        .collect::<Vec<_>>();

    let mut value = 0;
    loop {
        let mut halted = false;
        for (i, _) in phases.iter().enumerate() {
            let comp = computers.get_mut(i).expect("Computer not exists");
            comp.push_input(value);
            let status = comp.run();
            match status {
                ExecutionStatus::Halted => {
                    halted = true;
                }
                ExecutionStatus::WrongInstruction { code, pc } => {
                    return Err(format!("comp #{i} issued wrong instruction {code} at {pc}").into());
                }
                ExecutionStatus::WaitForInput => {}
            }
            value = comp
                .pop_output()
                .ok_or("empty output in 'thruster_feedback_output'")?;
        }
        if halted {
            break;
        }
    }
    Ok(value)
}

fn part1(program: &[Int]) -> Result<Int> {
    let outputs = PermutationIterator::from_array(&[0, 1, 2, 3, 4])
        .map(|arr| thruster_output(program, &arr))
        .collect::<Result<Vec<_>>>()?;
    outputs.into_iter().max().ok_or("no phase settings".into())
}

fn part2(program: &[Int]) -> Result<Int> {
    let outputs = PermutationIterator::from_array(&[5, 6, 7, 8, 9])
        .map(|arr| thruster_feedback_output(program, &arr))
        .collect::<Result<Vec<_>>>()?;
    outputs.into_iter().max().ok_or("no phase settings".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn output_check_1() -> Result<()> {
        let program = "3,15,3,16,1002,16,10,16,1,16,15,15,4,15,99,0,0";
        let program = parse(program)?;
        let out = thruster_output(&program, &[4, 3, 2, 1, 0])?;
        assert_eq!(out, 43210);
        Ok(())
    }

    #[test]
    fn output_check_2() -> Result<()> {
        let program = "3,23,3,24,1002,24,10,24,1002,23,-1,23,101,5,23,23,1,24,23,23,4,23,99,0,0";
        let program = parse(program)?;
        let out = thruster_output(&program, &[0, 1, 2, 3, 4])?;
        assert_eq!(out, 54321);
        Ok(())
    }

    #[test]
    fn output_check_3() -> Result<()> {
        let program = "3,31,3,32,1002,32,10,32,1001,31,-2,31,1007,31,0,33,1002,33,7,33,1,33,31,31,1,32,31,31,4,31,99,0,0,0";
        let program = parse(program)?;
        let out = thruster_output(&program, &[1, 0, 4, 3, 2])?;
        assert_eq!(out, 65210);
        Ok(())
    }

    #[test]
    fn feedback_output_check_1() -> Result<()> {
        let program =
            "3,26,1001,26,-4,26,3,27,1002,27,2,27,1,27,26,27,4,27,1001,28,-1,28,1005,28,6,99,0,0,5";
        let program = parse(program)?;
        let out = thruster_feedback_output(&program, &[9, 8, 7, 6, 5])?;
        assert_eq!(out, 139629729);
        Ok(())
    }

    #[test]
    fn feedback_output_check_2() -> Result<()> {
        let program = "3,52,1001,52,-5,52,3,53,1,52,56,54,1007,54,5,55,1005,55,26,1001,54,-5,54,1105,1,12,1,53,54,53,1008,54,0,55,1001,55,1,55,2,53,55,53,4,53,1001,56,-1,56,1005,56,6,99,0,0,0,0,10";
        let program = parse(program)?;
        let out = thruster_feedback_output(&program, &[9, 7, 8, 5, 6])?;
        assert_eq!(out, 18216);
        Ok(())
    }
}

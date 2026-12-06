use launcher::{ExitCode, Result};
use y2018::machine::{Machine, MachineInt, MachineProgram};

fn main() -> ExitCode {
    launcher::run("Day 19: Go With The Flow", parse, part1, part2)
}

fn parse(input: &str) -> Result<MachineProgram> {
    let lines = input.lines().map(str::to_string).collect::<Vec<_>>();
    MachineProgram::try_from(lines).map_err(|err| format!("invalid program: {err:?}").into())
}

fn exec(machine: &mut Machine, breakpoint: Option<usize>) {
    loop {
        if Some(machine.ip()) == breakpoint {
            break;
        }
        if !machine.exec_cycle() {
            break;
        }
    }
}

fn part1(program: &MachineProgram) -> Result<MachineInt> {
    let mut machine = Machine::with_program(program);
    exec(&mut machine, None);
    Ok(machine.reg(0))
}

fn part2(program: &MachineProgram) -> Result<MachineInt> {
    let mut machine = Machine::with_program(program);
    machine.set_reg(0, 1);
    exec(&mut machine, Some(1));
    Ok(reversed_func_improved(machine.reg(2)))
}

fn reversed_func_improved(r2: MachineInt) -> MachineInt {
    let mut r0 = 0;
    for r3 in 1..=r2 {
        for r1 in 1..=r2 {
            let val = r3 * r1;
            if val > r2 {
                break;
            }
            if val == r2 {
                r0 += r3;
                break;
            }
        }
    }
    r0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_1() -> Result<()> {
        let program = [
            "#ip 0",
            "seti 5 0 1",
            "seti 6 0 2",
            "addi 0 1 0",
            "addr 1 2 3",
            "setr 1 0 0",
            "seti 8 0 4",
            "seti 9 0 5",
        ];
        let input = parse(&program.join("\n"))?;
        assert_eq!(6, part1(&input)?);
        Ok(())
    }
}

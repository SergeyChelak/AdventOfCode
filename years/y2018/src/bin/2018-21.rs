use launcher::{ExitCode, Result};
use y2018::machine::{Machine, MachineProgram};

use std::collections::HashSet;

fn main() -> ExitCode {
    launcher::run("Day 21: Chronal Conversion", parse, part1, part2)
}

fn parse(input: &str) -> Result<MachineProgram> {
    let lines = input.lines().map(str::to_string).collect::<Vec<_>>();
    MachineProgram::try_from(lines).map_err(|err| format!("invalid program: {err:?}").into())
}

// Instructions 17..=25 divide R1 by 256 with a loop of increments (see the listing below):
// the quotient ends up in R2, R3 is left set and the program goes on from instruction 26.
const DIVISION_BEGIN: usize = 17;
const DIVISION_END: usize = 26;

/// Executes one instruction; the division loop is executed at once.
fn exec_cycle(machine: &mut Machine) -> bool {
    if machine.ip() != DIVISION_BEGIN {
        return machine.exec_cycle();
    }
    machine.set_reg(2, machine.reg(1) / 256);
    machine.set_reg(3, 1);
    machine.jump(DIVISION_END);
    true
}

fn part1(program: &MachineProgram) -> Result<isize> {
    let mut value: Option<isize> = None;
    let mut machine = Machine::with_program(program);
    while exec_cycle(&mut machine) {
        if machine.ip() == 28 {
            value = Some(machine.reg(4));
            break;
        }
    }
    value.ok_or("the program never reaches instruction 28".into())
}

fn part2(program: &MachineProgram) -> Result<isize> {
    let mut set = HashSet::new();
    let mut value: Option<isize> = None;
    let mut machine = Machine::with_program(program);
    loop {
        if machine.ip() == 28 {
            let reg = machine.reg(4);
            if set.contains(&reg) {
                break;
            }
            set.insert(reg);
            value = Some(reg);
        }
        if !exec_cycle(&mut machine) {
            break;
        }
    }
    value.ok_or("the program never reaches instruction 28".into())
}

/*

5:  R4 = 0
6:  R1 = R4 | 65536
    R4 = 2024736
8:  R2 = R1 & 255
    R4 += R2
    R4 &= 16777215
    R4 *= 65899
12: R4 &= 16777215
    if 256 > R1 {
        goto 28
    }
    R2 = 0
18: R3 = R2 + 1
    R3 *= 256
20: if R3 > R1 {
        goto 26
    }
    R2 += 1
    goto 18
26: R1 = R2
    goto 8
28: 28 if R4 == R0 {
        exit()
    }
    goto 6

*/

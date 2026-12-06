use crate::aoc2018::machine::Machine;
use crate::solution::Solution;
use crate::utils::*;

use std::{collections::HashSet, io};

use super::machine::MachineProgram;

pub struct AoC2018_21 {
    input: MachineProgram,
}

impl AoC2018_21 {
    pub fn new() -> io::Result<Self> {
        let lines = read_file_as_lines("input/aoc2018_21")?;
        let input = MachineProgram::try_from(lines)
            .map_err(|err| io::Error::other(format!("{:?}", err)))?;
        Ok(Self { input })
    }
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

impl Solution for AoC2018_21 {
    fn part_one(&self) -> String {
        let mut value: Option<isize> = None;
        let mut machine = Machine::with_program(&self.input);
        while exec_cycle(&mut machine) {
            if machine.ip() == 28 {
                value = Some(machine.reg(4));
                break;
            }
        }
        value.map(|x| x.to_string()).unwrap_or_default()
    }

    fn part_two(&self) -> String {
        let mut set = HashSet::new();
        let mut value: Option<isize> = None;
        let mut machine = Machine::with_program(&self.input);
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
        value.map(|x| x.to_string()).unwrap_or_default()
    }

    fn description(&self) -> String {
        "AoC 2018/Day 21: Chronal Conversion".to_string()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn aoc2018_21_input_load_test() -> io::Result<()> {
        let sol = AoC2018_21::new()?;
        assert!(!sol.input.program.is_empty());
        Ok(())
    }

    #[test]
    fn aoc2018_21_correctness() -> io::Result<()> {
        let sol = AoC2018_21::new()?;
        assert_eq!(sol.part_one(), "7129803");
        assert_eq!(sol.part_two(), "12284643");
        Ok(())
    }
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

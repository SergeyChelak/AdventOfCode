use launcher::{ExitCode, Result};

use std::str::FromStr;

fn main() -> ExitCode {
    launcher::run("Day 17: Chronospatial Computer", parse, part1, part2)
}

type Int = usize;

#[derive(Default, Clone)]
struct Machine {
    ra: Int,
    rb: Int,
    rc: Int,
    pc: usize,
    output: Vec<Int>,
    memory: Vec<Int>,
}

impl Machine {
    fn reset(&mut self) {
        self.ra = 0;
        self.rb = 0;
        self.rc = 0;
        self.pc = 0;
        self.output = Vec::new();
    }

    fn run(&mut self) -> Result<()> {
        while self.pc <= self.memory.len() - 2 {
            let opcode = self.memory[self.pc];
            let operand = self.memory[self.pc + 1];
            match opcode {
                0 => self.ra >>= self.combo_value(operand)?,
                1 => self.rb ^= operand,
                2 => self.rb = self.combo_value(operand)? % 8,
                3 => {
                    if self.ra != 0 {
                        self.pc = operand;
                        continue;
                    }
                }
                4 => self.rb ^= self.rc,
                5 => self.output.push(self.combo_value(operand)? % 8),
                6 => self.rb = self.ra >> self.combo_value(operand)?,
                7 => self.rc = self.ra >> self.combo_value(operand)?,
                _ => return Err(format!("unexpected opcode {opcode}").into()),
            };
            self.pc += 2;
        }
        Ok(())
    }

    fn combo_value(&self, operand: Int) -> Result<Int> {
        match operand {
            0..=3 => Ok(operand),
            4 => Ok(self.ra),
            5 => Ok(self.rb),
            6 => Ok(self.rc),
            _ => Err(format!("unexpected combo value {operand}").into()),
        }
    }

    fn formatted_output(&self) -> String {
        self.output
            .iter()
            .map(|x| x.to_string())
            .collect::<Vec<_>>()
            .join(",")
    }
}

impl FromStr for Machine {
    type Err = launcher::Error;

    fn from_str(value: &str) -> Result<Self> {
        let (registers, program) = value
            .split_once("\n\n")
            .ok_or("no empty line between the registers and the program")?;
        // parse registers
        let mut regs = [0; 4];
        let names = ["A", "B", "C"];
        for s in registers.split('\n') {
            let unknown = || format!("unknown register `{s}`");
            let (prefix, value) = s.split_once(": ").ok_or_else(unknown)?;
            let value = value.parse::<Int>().map_err(|_| unknown())?;
            for (i, name) in names.iter().enumerate() {
                if prefix.ends_with(name) {
                    regs[i] = value;
                    break;
                }
            }
        }
        // parse program
        let program = program
            .split_once(": ")
            .ok_or("invalid program format")?
            .1
            .split(',')
            .map(|s| s.trim())
            .map(|x| {
                x.parse::<Int>()
                    .map_err(|_| format!("invalid program value `{x}`"))
            })
            .collect::<std::result::Result<Vec<_>, _>>()?;
        // `run` reads an opcode together with its operand
        if program.len() < 2 {
            return Err("the program is shorter than one instruction".into());
        }

        Ok(Self {
            ra: regs[0],
            rb: regs[1],
            rc: regs[2],
            pc: 0,
            output: Vec::new(),
            memory: program,
        })
    }
}

fn parse(input: &str) -> Result<Machine> {
    input.parse()
}

fn part1(machine: &Machine) -> Result<String> {
    let mut machine = machine.clone();
    machine.run()?;
    Ok(machine.formatted_output())
}

fn part2(machine: &Machine) -> Result<Int> {
    let mut machine = machine.clone();
    let mut candidates = vec![0];
    for _ in 0..machine.memory.len() {
        let mut next = Vec::new();
        for candidate in &candidates {
            for num in 0..8 {
                let acc = (candidate << 3) | num;
                if acc == *candidate {
                    continue;
                }
                let output = {
                    machine.reset();
                    machine.ra = acc;
                    machine.run()?;
                    &machine.output
                    // function(acc_next);
                };
                if is_acceptable(output, &machine.memory) {
                    next.push(acc)
                };
            }
        }
        candidates = next;
    }
    candidates
        .iter()
        .min()
        .copied()
        .ok_or("result not found".into())
}

fn is_acceptable(arr: &[usize], target: &[usize]) -> bool {
    if arr.len() > target.len() {
        return false;
    }
    arr.iter()
        .rev()
        .zip(target.iter().rev())
        .all(|(a, b)| a == b)
}

// fn function(x: usize) -> Vec<usize> {
//     let mut ra = x;
//     let mut rb;
//     let mut rc;
//     let mut out = Vec::new();
//     loop {
//         rb = ra % 8;
//         rb ^= 1;
//         rc = ra >> rb;
//         rb ^= 5;
//         rb ^= rc;
//         out.push(rb % 8);
//         ra >>= 3;
//         if ra == 0 {
//             break;
//         }
//     }
//     out
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_machine() -> Result<()> {
        let input = "Register A: 729
Register B: 123
Register C: 345

Program: 0,1,5,4,3,0";
        let machine = input.parse::<Machine>()?;
        assert_eq!(machine.ra, 729);
        assert_eq!(machine.rb, 123);
        assert_eq!(machine.rc, 345);
        assert_eq!(machine.memory, vec![0, 1, 5, 4, 3, 0]);
        Ok(())
    }

    #[test]
    fn program_1() -> Result<()> {
        let mut machine = Machine {
            rc: 9,
            memory: vec![2, 6],
            ..Default::default()
        };
        machine.run()?;
        assert_eq!(machine.rb, 1);
        Ok(())
    }

    #[test]
    fn program_2() -> Result<()> {
        let mut machine = Machine {
            ra: 10,
            memory: vec![5, 0, 5, 1, 5, 4],
            ..Default::default()
        };
        machine.run()?;
        assert_eq!(machine.formatted_output(), "0,1,2");
        Ok(())
    }

    #[test]
    fn program_3() -> Result<()> {
        let mut machine = Machine {
            ra: 2024,
            memory: vec![0, 1, 5, 4, 3, 0],
            ..Default::default()
        };
        machine.run()?;
        assert_eq!(machine.formatted_output(), "4,2,5,6,7,7,7,7,3,1,0");
        assert_eq!(machine.ra, 0);
        Ok(())
    }

    #[test]
    fn case_2() -> Result<()> {
        let input = "Register A: 2024
Register B: 0
Register C: 0

Program: 0,3,5,4,3,0";
        let machine = parse(input)?;
        assert_eq!(part2(&machine)?, 117440);
        Ok(())
    }
}

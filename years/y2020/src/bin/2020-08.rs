use launcher::{ExitCode, Result};

use std::str::FromStr;

fn main() -> ExitCode {
    launcher::run("Day 8: Handheld Halting", parse, part1, part2)
}

type VmInt = isize;

struct Vm<'l> {
    pc: VmInt,
    memory: &'l [Instruction],
    value: VmInt,
}

impl<'l> Vm<'l> {
    fn new(memory: &'l [Instruction]) -> Self {
        Self {
            memory,
            pc: 0,
            value: 0,
        }
    }

    fn run(&mut self) -> Exit {
        let len = self.memory.len();
        let mut executed = vec![false; len];
        loop {
            if self.pc < 0 {
                break Exit::Error;
            }
            let pc = self.pc as usize;
            let Some(instr) = self.memory.get(pc) else {
                break Exit::Normal;
            };
            if executed[pc] {
                break Exit::Break;
            }
            executed[pc] = true;
            match instr {
                Instruction::Acc(val) => self.value += *val,
                Instruction::Nop(_) => {
                    // no op
                }
                Instruction::Jmp(val) => {
                    self.pc += *val;
                    continue;
                }
            }
            self.pc += 1;
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Exit {
    Break,
    Normal,
    Error,
}

#[derive(Debug, Clone)]
enum Instruction {
    Nop(VmInt),
    Acc(VmInt),
    Jmp(VmInt),
}

impl FromStr for Instruction {
    type Err = launcher::Error;

    fn from_str(value: &str) -> Result<Self> {
        let unknown = || format!("unknown instruction `{value}`");
        let (name, value) = value.split_once(" ").ok_or_else(unknown)?;
        let value = value.parse::<VmInt>().map_err(|_| unknown())?;

        match name {
            "nop" => Ok(Self::Nop(value)),
            "acc" => Ok(Self::Acc(value)),
            "jmp" => Ok(Self::Jmp(value)),
            _ => Err(unknown().into()),
        }
    }
}

fn parse(input: &str) -> Result<Vec<Instruction>> {
    input.lines().map(str::parse).collect()
}

fn part1(instructions: &[Instruction]) -> Result<VmInt> {
    let mut vm = Vm::new(instructions);
    let exit = vm.run();
    if !matches!(exit, Exit::Break) {
        return Err("the program does not get into a loop".into());
    }
    Ok(vm.value)
}

fn part2(instructions: &[Instruction]) -> Result<VmInt> {
    let mut memory = instructions.to_vec();
    for i in 0..memory.len() {
        let preserve = memory[i].clone();
        let replace = match preserve {
            Instruction::Acc(_) => continue,
            Instruction::Jmp(val) => Instruction::Nop(val),
            Instruction::Nop(val) => Instruction::Jmp(val),
        };
        memory[i] = replace;
        let mut vm = Vm::new(&memory);
        let exit = vm.run();
        if matches!(exit, Exit::Normal) {
            return Ok(vm.value);
        }
        memory[i] = preserve;
    }
    Err("no changed instruction lets the program terminate".into())
}

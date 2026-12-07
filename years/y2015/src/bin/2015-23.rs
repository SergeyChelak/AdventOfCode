use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 23: Opening the Turing Lock", parse, part1, part2)
}

#[derive(Debug, Copy, Clone)]
enum Instruction {
    Hlf(usize),
    Tpl(usize),
    Inc(usize),
    Jmp(isize),
    Jie(usize, isize),
    Jio(usize, isize),
}

impl Instruction {
    fn from_str(s: &str) -> Result<Self> {
        let (instr, param) = parsing::pair(s, ' ')?;
        Ok(match instr {
            "hlf" => Self::Hlf(Self::parse_reg(param)?),
            "tpl" => Self::Tpl(Self::parse_reg(param)?),
            "inc" => Self::Inc(Self::parse_reg(param)?),
            "jmp" => Self::Jmp(parsing::value(param)?),
            "jie" => {
                let (reg, offs) = Self::parse_reg_offset(param)?;
                Self::Jie(reg, offs)
            }
            "jio" => {
                let (reg, offs) = Self::parse_reg_offset(param)?;
                Self::Jio(reg, offs)
            }
            _ => return Err(format!("unexpected instruction `{instr}`").into()),
        })
    }

    fn parse_reg(s: &str) -> Result<usize> {
        match s {
            "a" => Ok(0),
            "b" => Ok(1),
            _ => Err(format!("unexpected register name `{s}`").into()),
        }
    }

    fn parse_reg_offset(s: &str) -> Result<(usize, isize)> {
        let (reg, offs) = parsing::pair(s, ", ")?;
        Ok((Self::parse_reg(reg)?, parsing::value(offs)?))
    }
}

struct Computer {
    pc: usize, // program counter
    register: [usize; 2],
    memory: Vec<Instruction>,
}

impl Computer {
    fn with_program(memory: Vec<Instruction>) -> Self {
        Self {
            pc: 0,
            register: [0usize; 2],
            memory,
        }
    }

    fn run(&mut self) {
        while self.pc < self.memory.len() {
            let inst = self.memory[self.pc];
            self.do_instruction(inst);
        }
    }

    fn do_instruction(&mut self, inst: Instruction) {
        match inst {
            Instruction::Hlf(reg) => {
                self.register[reg] >>= 1;
                self.pc += 1;
            }
            Instruction::Tpl(reg) => {
                self.register[reg] *= 3;
                self.pc += 1;
            }
            Instruction::Inc(reg) => {
                self.register[reg] += 1;
                self.pc += 1;
            }
            Instruction::Jmp(offset) => {
                self.pc = (self.pc as isize + offset) as usize;
            }
            Instruction::Jie(reg, offset) => {
                if self.register[reg].is_multiple_of(2) {
                    self.pc = (self.pc as isize + offset) as usize;
                } else {
                    self.pc += 1;
                }
            }
            Instruction::Jio(reg, offset) => {
                if self.register[reg] == 1 {
                    self.pc = (self.pc as isize + offset) as usize;
                } else {
                    self.pc += 1;
                }
            }
        }
    }

    fn reg_b(&self) -> usize {
        self.register[1]
    }
}

fn parse(input: &str) -> Result<Vec<Instruction>> {
    Ok(parsing::lines_with(input, Instruction::from_str)?)
}

fn part1(program: &[Instruction]) -> Result<usize> {
    let mut computer = Computer::with_program(program.to_vec());
    computer.run();
    Ok(computer.reg_b())
}

fn part2(program: &[Instruction]) -> Result<usize> {
    let mut computer = Computer::with_program(program.to_vec());
    computer.register[0] = 1;
    computer.run();
    Ok(computer.reg_b())
}

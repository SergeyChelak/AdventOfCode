use algo::remove_first_and_last;
use launcher::{ExitCode, Result};
use y2018::machine::{Instruction, Machine, MachineInt, REGISTERS_COUNT, Registers, TraceData};

use std::ops::Range;

fn main() -> ExitCode {
    launcher::run("Day 16: Chronal Classification", parse, part1, part2)
}

/// The opcodes of the 16 operations.
const OPCODES: Range<MachineInt> = 0..16;

#[derive(Clone, Copy, Debug)]
enum ParserState {
    None,
    Separator(usize),
    Log(TraceData),
    Instruction,
}

struct Parser {
    input: Vec<String>,
    out_1: Vec<TraceData>,
    out_2: Vec<Instruction>,
    state: ParserState,
}

impl Parser {
    fn new(input: Vec<String>) -> Self {
        Self {
            input,
            out_1: Vec::new(),
            out_2: Vec::new(),
            state: ParserState::None,
        }
    }

    #[allow(clippy::field_reassign_with_default)]
    fn parse(&mut self) -> Result<()> {
        for s in &self.input {
            let s = s.trim();
            if s.starts_with("Before") {
                let mut log_item = TraceData::default();
                log_item.before = Self::parse_reg_values(s)?;
                self.state = ParserState::Log(log_item);
            } else if s.starts_with("After") {
                let ParserState::Log(log_item) = &mut self.state else {
                    return Err(format!("no `Before` line for `{s}`").into());
                };
                log_item.after = Self::parse_reg_values(s)?;
            } else if s.is_empty() {
                let next_state = match &self.state {
                    ParserState::Log(log_item) => {
                        self.out_1.push(*log_item);
                        ParserState::Separator(1)
                    }
                    ParserState::Separator(count) => {
                        if *count > 1 {
                            ParserState::Instruction
                        } else {
                            ParserState::Separator(1 + count)
                        }
                    }
                    _ => self.state,
                };
                self.state = next_state;
            } else {
                let instr = Self::parse_instruction(s)?;
                match &mut self.state {
                    ParserState::Log(log_item) => log_item.instr = instr,
                    ParserState::Instruction => self.out_2.push(instr),
                    _ => return Err(format!("unexpected line `{s}`").into()),
                }
            }
        }
        Ok(())
    }

    fn parse_reg_values(s: &str) -> Result<Registers> {
        let (_, values) = s
            .split_once(": ")
            .ok_or_else(|| format!("invalid before/after state `{s}`"))?;
        let values = remove_first_and_last(values.trim())
            .split(", ")
            .map(|c| {
                c.parse::<MachineInt>()
                    .map_err(|_| format!("register should be int values `{c}`"))
            })
            .collect::<std::result::Result<Vec<MachineInt>, _>>()?;
        if values.len() > REGISTERS_COUNT {
            return Err(format!("too many register values in `{s}`").into());
        }
        let mut registers = [0; REGISTERS_COUNT];
        values.into_iter().enumerate().for_each(|(i, val)| {
            registers[i] = val;
        });
        Ok(registers)
    }

    fn parse_instruction(s: &str) -> Result<Instruction> {
        let instr: Instruction = s
            .split(' ')
            .map(|x| {
                x.parse::<MachineInt>()
                    .map_err(|_| format!("instruction values should be integers: `{s}`"))
            })
            .collect::<std::result::Result<Vec<MachineInt>, _>>()?
            .try_into()
            .map_err(|_| format!("amount of instruction parameters is invalid: `{s}`"))?;
        // the operation behind an opcode is not known yet, so every argument has to be
        // usable as a register
        let registers = 0..REGISTERS_COUNT as MachineInt;
        if !OPCODES.contains(&instr[0]) || !instr[1..].iter().all(|arg| registers.contains(arg)) {
            return Err(format!("opcode or register is out of range: `{s}`").into());
        }
        Ok(instr)
    }
}

struct Device {
    samples: Vec<TraceData>,
    program: Vec<Instruction>,
}

fn parse(input: &str) -> Result<Device> {
    let arr = input.lines().map(str::to_string).collect();
    let mut parser = Parser::new(arr);
    parser.parse()?;
    Ok(Device {
        samples: parser.out_1,
        program: parser.out_2,
    })
}

fn part1(device: &Device) -> Result<usize> {
    let mut machine = Machine::new();
    let count = device
        .samples
        .iter()
        .map(|data| machine.ambiguous_count(data))
        .filter(|x| *x > 2)
        .count();
    Ok(count)
}

fn part2(device: &Device) -> Result<MachineInt> {
    let mut count = 0usize;
    let mut machine = Machine::new();
    loop {
        device
            .samples
            .iter()
            .for_each(|data| machine.try_remap(data));
        let next = machine.remap_count();
        if next == count {
            break;
        }
        count = next;
    }
    if count != machine.instructions_count() {
        return Err("failed to remap instructions".into());
    }
    machine.reset();
    device
        .program
        .iter()
        .for_each(|arg| machine.exec_instruction(*arg));
    Ok(machine.reg(0))
}

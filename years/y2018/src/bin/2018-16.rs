use launcher::{ExitCode, Result};
use y2018::machine::{Instruction, Machine, MachineInt, REGISTERS_COUNT, Registers, TraceData};

use std::ops::Range;

fn main() -> ExitCode {
    launcher::run("Day 16: Chronal Classification", parse, part1, part2)
}

/// The opcodes of the 16 operations.
const OPCODES: Range<MachineInt> = 0..16;

struct Device {
    samples: Vec<TraceData>,
    program: Vec<Instruction>,
}

fn parse(input: &str) -> Result<Device> {
    let (samples, program) = parsing::pair(input, "\n\n\n\n")?;
    Ok(Device {
        samples: parsing::blocks_with(samples, parse_sample)?,
        program: parsing::lines_with(program, parse_instruction)?,
    })
}

fn parse_sample(block: &str) -> Result<TraceData> {
    let lines = block.lines().collect::<Vec<_>>();
    let &[before, instr, after] = lines.as_slice() else {
        return Err("a sample is registers before, an instruction and registers after".into());
    };
    Ok(TraceData {
        before: parse_reg_values(before)?,
        instr: parse_instruction(instr)?,
        after: parse_reg_values(after)?,
    })
}

fn parse_reg_values(s: &str) -> Result<Registers> {
    let values = parsing::numbers::<MachineInt>(s)?;
    if values.len() > REGISTERS_COUNT {
        return Err("too many register values".into());
    }
    let mut registers = [0; REGISTERS_COUNT];
    registers[..values.len()].copy_from_slice(&values);
    Ok(registers)
}

fn parse_instruction(s: &str) -> Result<Instruction> {
    let instr: Instruction = parsing::list::<MachineInt>(s, ' ')?
        .try_into()
        .map_err(|_| "an instruction is an opcode and three arguments")?;
    // the operation behind an opcode is not known yet, so every argument has to be
    // usable as a register
    let registers = 0..REGISTERS_COUNT as MachineInt;
    if !OPCODES.contains(&instr[0]) || !instr[1..].iter().all(|arg| registers.contains(arg)) {
        return Err("opcode or register is out of range".into());
    }
    Ok(instr)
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

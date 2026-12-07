use launcher::{ExitCode, NoAnswer, Result};

use std::collections::HashMap;

fn main() -> ExitCode {
    launcher::run("Day 25: The Halting Problem", parse, part1, part2)
}

fn split_block(input: &str) -> Result<Vec<String>> {
    input
        .split('\n')
        .map(|x| x.trim())
        .map(|x| {
            let mut chars = x.chars();
            chars.next_back().ok_or("empty line in a block")?;
            Ok(chars.as_str().to_string())
        })
        .collect()
}

fn token_rev_index(input: &str, index: usize) -> Option<&str> {
    input.split(' ').rev().skip(index).take(1).last()
}

#[derive(Debug)]
enum TapeDirection {
    Left,
    Right,
}

type StateId = char;

#[derive(Debug)]
struct Command {
    write: u8,
    tape_direction: TapeDirection,
    next_state_id: StateId,
}

struct State {
    id: StateId,
    commands: [Command; 2],
}

struct Blueprint {
    initial_state_id: StateId,
    steps: usize,
    states: HashMap<StateId, [Command; 2]>,
}

fn parse(input: &str) -> Result<Blueprint> {
    let blocks = input.trim().split("\n\n").collect::<Vec<&str>>();
    let (initial_state_id, steps) = parse_header(blocks[0])?;
    let mut states: HashMap<StateId, [Command; 2]> = HashMap::new();
    for block in blocks.iter().skip(1) {
        let state = parse_state(block)?;
        states.insert(state.id, state.commands);
    }
    Ok(Blueprint {
        initial_state_id,
        steps,
        states,
    })
}

fn parse_header(input: &str) -> Result<(char, usize)> {
    let lines = split_block(input)?;
    if lines.len() < 2 {
        return Err(format!("incomplete header `{input}`").into());
    }
    let initial_state = token_rev_index(&lines[0], 0)
        .and_then(|token| token.parse::<char>().ok())
        .ok_or_else(|| format!("no start state in `{}`", lines[0]))?;
    let steps = token_rev_index(&lines[1], 1)
        .and_then(|token| token.parse::<usize>().ok())
        .ok_or_else(|| format!("no steps count in `{}`", lines[1]))?;
    Ok((initial_state, steps))
}

fn parse_state(input: &str) -> Result<State> {
    let lines = split_block(input)?;
    if lines.len() < 9 {
        return Err(format!("incomplete state `{}`", lines[0]).into());
    }
    let state_id = token_rev_index(&lines[0], 0)
        .and_then(|token| token.parse::<char>().ok())
        .ok_or_else(|| format!("no state id in `{}`", lines[0]))?;
    let commands = [&lines[1..5], &lines[5..]]
        .iter()
        .map(|x| {
            // the value on the tape chooses one of the two commands
            let val = token_rev_index(&x[1], 0)
                .and_then(|token| token.parse::<u8>().ok())
                .filter(|val| *val < 2)
                .ok_or_else(|| format!("unknown value to write in `{}`", x[1]))?;
            let tape_direction =
                token_rev_index(&x[2], 0).ok_or_else(|| format!("no direction in `{}`", x[2]))?;
            let tape_direction = if tape_direction == "left" {
                TapeDirection::Left
            } else {
                TapeDirection::Right
            };
            let next_state_id = token_rev_index(&x[3], 0)
                .and_then(|token| token.parse::<char>().ok())
                .ok_or_else(|| format!("no next state id in `{}`", x[3]))?;
            Ok(Command {
                write: val,
                tape_direction,
                next_state_id,
            })
        })
        .collect::<Result<Vec<Command>>>()?;
    Ok(State {
        id: state_id,
        commands: commands.try_into().expect("Incorrect amount of commands"),
    })
}

fn part1(blueprint: &Blueprint) -> Result<usize> {
    let mut tape: HashMap<isize, u8> = HashMap::new();
    let mut ptr = 0isize;
    let mut cur_state_id = blueprint.initial_state_id;
    for _ in 0..blueprint.steps {
        let val = tape.entry(ptr).or_insert(0);
        let command = &blueprint
            .states
            .get(&cur_state_id)
            .ok_or_else(|| format!("state `{cur_state_id}` not found"))?[*val as usize];
        *val = command.write;
        ptr += match command.tape_direction {
            TapeDirection::Left => -1,
            TapeDirection::Right => 1,
        };
        cur_state_id = command.next_state_id;
    }
    Ok(tape.values().map(|x| *x as usize).sum::<usize>())
}

/// The last day of the year has one part.
fn part2(_: &Blueprint) -> Result<NoAnswer> {
    Ok(NoAnswer)
}

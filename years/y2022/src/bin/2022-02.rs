use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 2: Rock Paper Scissors", parse, part1, part2)
}

type Pair = (char, char);

fn parse(input: &str) -> Result<Vec<Pair>> {
    input
        .lines()
        .map(|row| {
            let unknown = || format!("unknown round `{row}`");
            let mut iter = row.chars();
            let first = iter.next().ok_or_else(unknown)?;
            _ = iter.next(); // skip space
            let second = iter.next().ok_or_else(unknown)?;
            if !matches!(first, 'A'..='C') || !matches!(second, 'X'..='Z') {
                return Err(unknown().into());
            }
            Ok((first, second))
        })
        .collect()
}

fn part1(rounds: &[Pair]) -> Result<usize> {
    Ok(rounds.iter().map(scores_1).sum::<usize>())
}

fn part2(rounds: &[Pair]) -> Result<usize> {
    Ok(rounds.iter().map(scores_2).sum::<usize>())
}

const WIN: usize = 6;
const DRAW: usize = 3;
const LOSE: usize = 0;

fn scores_1(pair: &Pair) -> usize {
    let player = (pair.1 as u8 - b'X') as usize;
    let opponent = (pair.0 as u8 - b'A') as usize;

    1 + player
        + if player == opponent {
            DRAW
        } else if (player + 3 - 1) % 3 == opponent {
            WIN
        } else {
            LOSE
        }
}

fn scores_2(pair: &Pair) -> usize {
    // X means you need to lose,
    // Y means you need to end the round in a draw, and
    // Z means you need to win
    let index = (pair.0 as u8 - b'A') as usize;
    1 + match pair.1 {
        'X' => LOSE + (index + 3 - 1) % 3,
        'Y' => DRAW + index,
        'Z' => WIN + (index + 3 + 1) % 3,
        _ => unreachable!(),
    }
}

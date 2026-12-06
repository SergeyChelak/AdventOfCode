use launcher::{ExitCode, Result};

use std::collections::HashSet;
use std::str::FromStr;

fn main() -> ExitCode {
    launcher::run("Day 4: Scratchcards", parse, part1, part2)
}

struct Card {
    win_numbers: HashSet<u32>,
    current: HashSet<u32>,
}

impl Card {
    fn matches_count(&self) -> usize {
        self.current.intersection(&self.win_numbers).count()
    }
}

impl FromStr for Card {
    type Err = launcher::Error;

    fn from_str(value: &str) -> Result<Self> {
        let unknown = || format!("unknown card `{value}`");
        let (_, card_info) = value.split_once(": ").ok_or_else(unknown)?;
        let (win_numbers, card_numbers) = card_info.split_once(" | ").ok_or_else(unknown)?;

        let parse_numbers = |s: &str| -> Result<HashSet<u32>> {
            s.split_whitespace()
                .map(|x| x.parse::<u32>().map_err(|_| unknown().into()))
                .collect::<Result<HashSet<_>>>()
        };
        Ok(Card {
            win_numbers: parse_numbers(win_numbers)?,
            current: parse_numbers(card_numbers)?,
        })
    }
}

fn parse(input: &str) -> Result<Vec<Card>> {
    let cards = input
        .lines()
        .map(str::parse)
        .collect::<Result<Vec<Card>>>()?;
    let wins_missing_cards = cards
        .iter()
        .enumerate()
        .any(|(i, card)| i + card.matches_count() >= cards.len());
    if wins_missing_cards {
        return Err("a card wins copies of cards past the end of the table".into());
    }
    Ok(cards)
}

fn part1(cards: &[Card]) -> Result<i32> {
    let points = cards.iter().fold(0, |acc, card| {
        let matches = card.matches_count();
        if matches > 0 {
            acc + (1 << (matches - 1))
        } else {
            acc
        }
    });
    Ok(points)
}

fn part2(cards: &[Card]) -> Result<usize> {
    let mut instances = vec![1usize; cards.len()];
    for (i, card) in cards.iter().enumerate() {
        let matches = card.matches_count();
        for j in 1..=matches {
            instances[j + i] += instances[i];
        }
    }
    Ok(instances.iter().sum::<usize>())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex2() -> Result<()> {
        let lines = [
            "Card 1: 41 48 83 86 17 | 83 86  6 31 17  9 48 53",
            "Card 2: 13 32 20 16 61 | 61 30 68 82 17 32 24 19",
            "Card 3:  1 21 53 59 44 | 69 82 63 72 16 21 14  1",
            "Card 4: 41 92 73 84 69 | 59 84 76 51 58  5 54 83",
            "Card 5: 87 83 26 28 32 | 88 30 70 12 93 22 82 36",
            "Card 6: 31 18 13 56 72 | 74 77 10 23 35 67 36 11",
        ];
        let cards = parse(&lines.join("\n"))?;
        assert_eq!(30, part2(&cards)?);
        Ok(())
    }
}

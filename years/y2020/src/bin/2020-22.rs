use launcher::{ExitCode, Result};

use std::{
    collections::{HashSet, VecDeque},
    hash::Hash,
};

fn main() -> ExitCode {
    launcher::run("Day 22: Crab Combat", parse, part1, part2)
}

type Int = usize;
type Queue = VecDeque<Int>;

#[derive(Clone, Copy)]
enum Outcome {
    FirstWin,
    SecondWin,
}

struct Decks {
    player1: Queue,
    player2: Queue,
}

fn parse(input: &str) -> Result<Decks> {
    let (inp1, inp2) = input
        .split_once("\n\n")
        .ok_or("no empty line between the decks")?;

    let parse = |s: &str| -> Result<Queue> {
        s.split('\n')
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .skip(1)
            .map(|s| {
                s.parse::<Int>()
                    .map_err(|_| format!("invalid player card value `{s}`").into())
            })
            .collect()
    };

    let decks = Decks {
        player1: parse(inp1)?,
        player2: parse(inp2)?,
    };

    let mut cards = HashSet::new();
    let mut all_cards = decks.player1.iter().chain(&decks.player2);
    if let Some(card) = all_cards.find(|card| !cards.insert(**card)) {
        return Err(format!("card {card} occurs twice").into());
    }

    Ok(decks)
}

fn simulate(decks: &Decks, combat: impl Fn(&mut Queue, &mut Queue) -> Outcome) -> Int {
    let mut queue1 = decks.player1.clone();
    let mut queue2 = decks.player2.clone();
    let q = match combat(&mut queue1, &mut queue2) {
        Outcome::FirstWin => queue1,
        Outcome::SecondWin => queue2,
    };
    scores(&q)
}

fn part1(decks: &Decks) -> Result<Int> {
    Ok(simulate(decks, regular_combat))
}

fn part2(decks: &Decks) -> Result<Int> {
    Ok(simulate(decks, recursive_combat))
}

fn regular_combat(queue1: &mut Queue, queue2: &mut Queue) -> Outcome {
    while !queue1.is_empty() && !queue2.is_empty() {
        let card1 = queue1
            .pop_front()
            .expect("Unreachable: player1 queue is empty");
        let card2 = queue2
            .pop_front()
            .expect("Unreachable: player2 queue is empty");
        assert_ne!(card1, card2);

        if card1 > card2 {
            queue1.push_back(card1);
            queue1.push_back(card2);
        } else {
            queue2.push_back(card2);
            queue2.push_back(card1);
        }
    }

    if queue2.is_empty() {
        Outcome::FirstWin
    } else {
        Outcome::SecondWin
    }
}

fn recursive_combat(queue1: &mut Queue, queue2: &mut Queue) -> Outcome {
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    struct State {
        h1: u64,
        h2: u64,
    }

    impl State {
        fn with(q1: &Queue, q2: &Queue) -> Self {
            let queue_hash = |q: &Queue| -> u64 {
                let mut h = std::hash::DefaultHasher::new();
                q.iter().for_each(|val| val.hash(&mut h));
                std::hash::Hasher::finish(&h)
            };

            Self {
                h1: queue_hash(q1),
                h2: queue_hash(q2),
            }
        }
    }

    fn queue_clone(q: &Queue, count: usize) -> Queue {
        q.iter().take(count).cloned().collect::<Queue>()
    }

    fn simulate(q1: &mut Queue, q2: &mut Queue) -> Outcome {
        let mut states: HashSet<State> = HashSet::new();
        while !q1.is_empty() && !q2.is_empty() {
            let state = State::with(q1, q2);
            if states.contains(&state) {
                return Outcome::FirstWin;
            }
            states.insert(state);

            let card1 = q1.pop_front().expect("Unreachable: player1 queue is empty");
            let card2 = q2.pop_front().expect("Unreachable: player2 queue is empty");
            assert_ne!(card1, card2);

            let winner = if card1 <= q1.len() && card2 <= q2.len() {
                let mut sub_queue1 = queue_clone(q1, card1);
                let mut sub_queue2 = queue_clone(q2, card2);
                simulate(&mut sub_queue1, &mut sub_queue2)
            } else if card1 > card2 {
                Outcome::FirstWin
            } else {
                Outcome::SecondWin
            };

            if matches!(winner, Outcome::FirstWin) {
                q1.push_back(card1);
                q1.push_back(card2);
            } else {
                q2.push_back(card2);
                q2.push_back(card1);
            }
        }

        if q2.is_empty() {
            Outcome::FirstWin
        } else {
            Outcome::SecondWin
        }
    }

    simulate(queue1, queue2)
}

fn scores(queue: &Queue) -> Int {
    let size = queue.len();
    queue
        .iter()
        .enumerate()
        // .inspect(|(idx, x)| println!("{} * {}", x, size - idx))
        .map(|(idx, x)| x * (size - idx))
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case1() -> Result<()> {
        assert_eq!(part1(&example()?)?, 306);
        Ok(())
    }

    #[test]
    fn case2() -> Result<()> {
        assert_eq!(part2(&example()?)?, 291);
        Ok(())
    }

    fn example() -> Result<Decks> {
        let input = "Player 1:
        9
        2
        6
        3
        1

        Player 2:
        5
        8
        4
        7
        10";
        parse(input)
    }
}

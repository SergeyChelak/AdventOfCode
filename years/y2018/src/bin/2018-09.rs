use launcher::{ExitCode, Result};

use std::collections::LinkedList;

fn main() -> ExitCode {
    launcher::run("Day 9: Marble Mania", parse, part1, part2)
}

struct Game {
    players: usize,
    marbles: usize,
}

fn parse(input: &str) -> Result<Game> {
    let game = input.trim_end();
    let unknown = || format!("unknown game `{game}`");
    let (players, marbles) = game
        .strip_suffix(" points")
        .and_then(|s| s.split_once(" players; last marble is worth "))
        .ok_or_else(unknown)?;
    let players = players.parse::<usize>().map_err(|_| unknown())?;
    let marbles = marbles.parse::<usize>().map_err(|_| unknown())?;
    if players == 0 {
        return Err("a game without players".into());
    }
    Ok(Game { players, marbles })
}

fn part1(game: &Game) -> Result<usize> {
    Ok(max_scores(game.marbles, game.players))
}

fn part2(game: &Game) -> Result<usize> {
    Ok(max_scores(game.marbles * 100, game.players))
}

fn max_scores(marbles: usize, players: usize) -> usize {
    let mut circle: LinkedList<usize> = LinkedList::new();
    circle.push_back(0);
    let mut scores = vec![0usize; players];
    for marble in 1..=marbles {
        if marble % 23 == 0 {
            let player = (marble - 1) % players;
            for _ in 0..7 {
                let val = circle.pop_back().unwrap();
                circle.push_front(val);
            }
            let val = circle.pop_back().unwrap();
            scores[player] += marble + val;
            let val = circle.pop_front().unwrap();
            circle.push_back(val);
        } else {
            let val = circle.pop_front().unwrap();
            circle.push_back(val);

            circle.push_back(marble);
        }
    }
    *scores.iter().max().expect("Scores map is empty")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example1() -> Result<()> {
        // players, marbles, high scores
        let data = [
            (9, 25, 32),
            (10, 1618, 8317),
            (13, 7999, 146373),
            (17, 1104, 2764),
            (21, 6111, 54718),
            (30, 5807, 37305),
        ];
        for x in data {
            let game = Game {
                players: x.0,
                marbles: x.1,
            };
            assert_eq!(part1(&game)?, x.2);
        }
        Ok(())
    }
}

use algo::Point2d;
use launcher::{ExitCode, Result};

use std::collections::HashMap;

fn main() -> ExitCode {
    launcher::run("Day 20: A Regular Map", parse, part1, part2)
}

type Expression = Vec<char>;
type Coordinate = Point2d<isize>;

fn parse(input: &str) -> Result<Expression> {
    Ok(input.trim_end().chars().collect())
}

fn part1(regex: &Expression) -> Result<usize> {
    let map = build_map(regex)?;
    Ok(*map.values().max().unwrap())
}

fn part2(regex: &Expression) -> Result<usize> {
    let map = build_map(regex)?;
    Ok(map.values().filter(|x| **x >= 1000).count())
}

fn build_map(regex: &Expression) -> Result<HashMap<Coordinate, usize>> {
    let mut current = Coordinate::zero();
    let mut map = HashMap::<Coordinate, usize>::new();
    map.insert(current, 0);
    let mut stack = Vec::<Coordinate>::new();
    for ch in regex {
        match ch {
            '(' => stack.push(current),
            ')' => current = stack.pop().ok_or("`)` without `(`")?,
            '|' => current = *stack.last().ok_or("`|` outside of parentheses")?,
            _ => {
                if let Some(next) = move_coordinate(current, *ch) {
                    let dist = map.get(&current).unwrap() + 1;
                    let prev_dist = map.entry(next).or_insert(dist);
                    *prev_dist = dist.min(*prev_dist);
                    current = next;
                }
            }
        }
    }
    Ok(map)
}

fn move_coordinate(mut coordinate: Coordinate, direction: char) -> Option<Coordinate> {
    match direction {
        'N' => {
            coordinate.y -= 1;
        }
        'S' => {
            coordinate.y += 1;
        }
        'W' => {
            coordinate.x -= 1;
        }
        'E' => {
            coordinate.x += 1;
        }
        _ => return None,
    }
    Some(coordinate)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples_part1() -> Result<()> {
        let cases = [
            ("^WNE$", 3),
            ("^ENWWW(NEEE|SSE(EE|N))$", 10),
            ("^ENNWSWW(NEWS|)SSSEEN(WNSE|)EE(SWEN|)NNN$", 18),
            ("^ESSWWN(E|NNENN(EESS(WNSE|)SSS|WWWSSSSE(SW|NNNE)))$", 23),
            (
                "^WSSEESWWWNW(S|NENNEEEENN(ESSSSW(NWSW|SSEN)|WSWWN(E|WWS(E|SS))))$",
                31,
            ),
        ];
        for (input, output) in cases {
            let regex = parse(input)?;
            assert_eq!(part1(&regex)?, output);
        }
        Ok(())
    }
}

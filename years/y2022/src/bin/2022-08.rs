use algo::{Direction, Point2d, Vec2};
use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 8: Treetop Tree House", parse, part1, part2)
}

type Int = u32;
type Point = Point2d<usize>;

fn parse(input: &str) -> Result<Vec2<Int>> {
    let map = input
        .lines()
        .map(|x| {
            x.chars()
                .map(|ch| ch.to_digit(10).ok_or("only digits allowed in the input"))
                .collect::<std::result::Result<Vec<_>, _>>()
        })
        .collect::<std::result::Result<Vec<_>, _>>()?;
    if map.iter().any(|row| row.len() != map[0].len()) {
        return Err("lines of different length".into());
    }
    Ok(map)
}

fn part1(map: &Vec2<Int>) -> Result<usize> {
    let mut total = 0;
    for (y, row) in map.iter().enumerate() {
        for (x, _) in row.iter().enumerate() {
            let point = Point::new(x, y);
            if is_visible(map, &point) {
                total += 1;
            }
        }
    }
    Ok(total)
}

fn part2(map: &Vec2<Int>) -> Result<usize> {
    let mut score = 0;
    for (y, row) in map.iter().enumerate() {
        for (x, _) in row.iter().enumerate() {
            let point = Point::new(x, y);
            score = score.max(scenic_score(map, &point))
        }
    }
    Ok(score)
}

fn is_visible(map: &Vec2<Int>, point: &Point) -> bool {
    let rows = map.len();
    let cols = map[point.y].len();

    let current = map[point.y][point.x];

    for dir in Direction::all() {
        let mut p = *point;
        let mut is_lower = true;
        while let Some(next) = p.safe_moved_by(&dir) {
            if next.y >= rows || next.x >= cols {
                break;
            }
            let val = map[next.y][next.x];
            is_lower = val < current;
            if !is_lower {
                break;
            }
            p = next;
        }
        if is_lower {
            return true;
        }
    }
    false
}

fn scenic_score(map: &Vec2<Int>, point: &Point) -> usize {
    let rows = map.len();
    let cols = map[point.y].len();
    let current = map[point.y][point.x];
    Direction::all()
        .iter()
        .map(|dir| {
            let mut p = *point;
            let mut steps = 0;
            while let Some(next) = p.safe_moved_by(dir) {
                if next.y >= rows || next.x >= cols {
                    break;
                }
                steps += 1;
                if map[next.y][next.x] >= current {
                    break;
                }
                p = next;
            }
            steps
        })
        .product::<usize>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_1() -> Result<()> {
        assert_eq!(part1(&example()?)?, 21);
        Ok(())
    }

    #[test]
    fn case_2() -> Result<()> {
        assert_eq!(part2(&example()?)?, 8);
        Ok(())
    }

    fn example() -> Result<Vec2<Int>> {
        let input = ["30373", "25512", "65332", "33549", "35390"];
        parse(&input.join("\n"))
    }
}

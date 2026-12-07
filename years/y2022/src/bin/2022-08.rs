use algo::{Direction, Grid, Point2d};
use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 8: Treetop Tree House", parse, part1, part2)
}

type Int = u32;
type Point = Point2d<usize>;
type Forest = Grid<Int, usize>;

fn parse(input: &str) -> Result<Forest> {
    input.parse::<Grid<char, usize>>()?.try_map(|ch| {
        ch.to_digit(10)
            .ok_or_else(|| "only digits allowed in the input".into())
    })
}

fn part1(map: &Forest) -> Result<usize> {
    Ok(map.points().filter(|point| is_visible(map, *point)).count())
}

fn part2(map: &Forest) -> Result<usize> {
    let scores = map.points().map(|point| scenic_score(map, point));
    Ok(scores.max().unwrap_or(0))
}

fn is_visible(map: &Forest, point: Point) -> bool {
    let current = map[point];
    Direction::ALL
        .into_iter()
        .any(|dir| map.ray(point, dir).all(|(_, val)| *val < current))
}

fn scenic_score(map: &Forest, point: Point) -> usize {
    let current = map[point];
    Direction::ALL
        .into_iter()
        .map(|dir| {
            let mut steps = 0;
            for (_, val) in map.ray(point, dir) {
                steps += 1;
                if *val >= current {
                    break;
                }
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

    fn example() -> Result<Forest> {
        let input = ["30373", "25512", "65332", "33549", "35390"];
        parse(&input.join("\n"))
    }
}

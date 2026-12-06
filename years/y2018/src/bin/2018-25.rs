use algo::search;
use launcher::{ExitCode, NoAnswer, Result};

fn main() -> ExitCode {
    launcher::run("Day 25: Four-Dimensional Adventure", parse, part1, part2)
}

const DIM: usize = 4;
type Int = i32;
type Coordinate = [Int; DIM];

fn parse(input: &str) -> Result<Vec<Coordinate>> {
    input.lines().map(parse_coordinate).collect()
}

fn part1(points: &[Coordinate]) -> Result<usize> {
    Ok(constellations(points))
}

/// The last day of the year has one part.
fn part2(_: &[Coordinate]) -> Result<NoAnswer> {
    Ok(NoAnswer)
}

fn constellations(points: &[Coordinate]) -> usize {
    let mut count = 0;
    let mut seen = vec![false; points.len()];
    for (i, _) in points.iter().enumerate() {
        if seen[i] {
            continue;
        }
        for pos in constellation(points, i) {
            seen[pos] = true;
        }
        count += 1;
    }
    count
}

fn constellation(points: &[Coordinate], pos: usize) -> Vec<usize> {
    let close = |pos: &usize| {
        let from = &points[*pos];
        let others = points.iter().enumerate();
        others
            .filter(move |(_, to)| distance(from, to) <= 3)
            .map(|(i, _)| i)
    };
    let members = search::reachable([pos], close);
    members.map(|(pos, _)| pos).collect()
}

fn distance(a: &Coordinate, b: &Coordinate) -> Int {
    a.iter().zip(b.iter()).map(|(a, b)| (a - b).abs()).sum()
}

fn parse_coordinate(s: &str) -> Result<Coordinate> {
    let coords = s
        .split(',')
        .map(|x| {
            x.parse::<Int>()
                .map_err(|_| format!("non integer coordinate value in `{s}`"))
        })
        .collect::<std::result::Result<Vec<Int>, _>>()?;
    coords
        .try_into()
        .map_err(|_| format!("invalid coordinate size: `{s}`").into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex1() -> Result<()> {
        let inp = " 0,0,0,0
            3,0,0,0
            0,3,0,0
            0,0,3,0
            0,0,0,3
            0,0,0,6
            9,0,0,0
            12,0,0,0";
        let points = from_str(inp)?;
        assert_eq!(part1(&points)?, 2);
        Ok(())
    }

    #[test]
    fn ex2() -> Result<()> {
        let inp = "-1,2,2,0
            0,0,2,-2
            0,0,0,-2
            -1,2,0,0
            -2,-2,-2,2
            3,0,2,-1
            -1,3,2,2
            -1,0,-1,0
            0,2,1,-2
            3,0,0,0";
        let points = from_str(inp)?;
        assert_eq!(part1(&points)?, 4);
        Ok(())
    }

    #[test]
    fn ex3() -> Result<()> {
        let inp = "1,-1,0,1
            2,0,-1,0
            3,2,-1,0
            0,0,3,1
            0,0,-1,-1
            2,3,-2,0
            -2,2,0,0
            2,-2,0,-1
            1,-1,0,-1
            3,2,0,2";
        let points = from_str(inp)?;
        assert_eq!(part1(&points)?, 3);
        Ok(())
    }

    #[test]
    fn ex4() -> Result<()> {
        let inp = "1,-1,-1,-2
            -2,-2,0,1
            0,2,1,3
            -2,3,-2,1
            0,2,3,-2
            -1,-1,1,-2
            0,-2,-1,0
            -2,2,3,-1
            1,2,2,0
            -1,-2,0,-2";
        let points = from_str(inp)?;
        assert_eq!(part1(&points)?, 8);
        Ok(())
    }

    fn from_str(s: &str) -> Result<Vec<Coordinate>> {
        let lines = s.split('\n').map(|x| x.trim()).collect::<Vec<&str>>();
        parse(&lines.join("\n"))
    }
}

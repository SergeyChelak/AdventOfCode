use algo::{Grid, Permutable, Point2d, search};
use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 24: Air Duct Spelunking", parse, part1, part2)
}

type Position = Point2d<usize>;

type Ducts = Grid<char, usize>;

fn bfs_path_len(ducts: &Ducts, start: &Position, finish: &Position) -> Option<usize> {
    let passages = |from: &Position| {
        let tiles = ducts.neighbors(*from).filter(|(_, tile)| **tile != '#');
        tiles.map(|(next, _)| next)
    };
    search::bfs(*start, passages, |position| position == finish)
}

type Weights = Vec<Vec<usize>>;

fn parse(input: &str) -> Result<Weights> {
    let ducts: Ducts = input.parse()?;
    let mut points = Vec::new();
    for (pos, ch) in ducts.iter() {
        if ch.is_numeric() {
            let number = ch
                .to_digit(10)
                .ok_or_else(|| format!("unexpected char `{ch}`"))?;
            points.push((number as usize, pos));
        }
    }
    if points.is_empty() {
        return Err("no numbered locations".into());
    }
    points.sort_by_key(|a| a.0);
    let points = points
        .iter()
        .map(|(_, pos)| *pos)
        .collect::<Vec<Position>>();

    let len = points.len();
    let mut weights = vec![vec![usize::MAX; len]; len];
    for i in 0..len - 1 {
        for j in i + 1..len {
            let a = points[i];
            let b = points[j];
            let dist =
                bfs_path_len(&ducts, &a, &b).ok_or("no path between two numbered locations")?;
            weights[i][j] = dist;
            weights[j][i] = dist;
        }
    }
    Ok(weights)
}

fn part1(weights: &Weights) -> Result<usize> {
    let len = weights.len();
    let mut total = usize::MAX;
    (1..len)
        .collect::<Vec<usize>>()
        .permut_iter()
        .for_each(|arr| {
            let mut sum = 0usize;
            let mut prev = 0;
            for idx in arr {
                sum += weights[prev][idx];
                prev = idx;
            }
            total = total.min(sum);
        });
    Ok(total)
}

fn part2(weights: &Weights) -> Result<usize> {
    let len = weights.len();
    let mut total = usize::MAX;
    (1..len)
        .collect::<Vec<usize>>()
        .permut_iter()
        .for_each(|arr| {
            let mut sum = 0usize;
            let mut prev = 0;
            for idx in arr {
                sum += weights[prev][idx];
                prev = idx;
            }
            sum += weights[prev][0];
            total = total.min(sum);
        });
    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() -> Result<()> {
        let lines = [
            "###########",
            "#0.1.....2#",
            "#.#######.#",
            "#4.......3#",
            "###########",
        ];
        let weights = parse(&lines.join("\n"))?;
        assert_eq!(part1(&weights)?, 14);
        Ok(())
    }
}

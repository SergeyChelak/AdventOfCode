use algo::Point2d;
use launcher::{Context, ExitCode, NoAnswer, Result};

use std::collections::HashSet;
use std::str::FromStr;

fn main() -> ExitCode {
    launcher::run("Day 13: Transparent Origami", parse, part1, part2)
}

type Int = usize;
type Dot = Point2d<Int>;

enum Fold {
    Up(Int),
    Left(Int),
}

impl FromStr for Fold {
    type Err = launcher::Error;

    fn from_str(value: &str) -> Result<Self> {
        let unknown = || format!("unknown fold `{value}`");
        let (axe, num) = value
            .strip_prefix("fold along")
            .ok_or_else(unknown)?
            .trim()
            .split_once('=')
            .ok_or_else(unknown)?;
        let num = num.parse::<Int>().map_err(|_| unknown())?;
        match axe {
            "x" => Ok(Fold::Left(num)),
            "y" => Ok(Fold::Up(num)),
            _ => Err(unknown().into()),
        }
    }
}

struct Paper {
    dots: Vec<Dot>,
    folds: Vec<Fold>,
}

fn parse(data: &str) -> Result<Paper> {
    let (dots, folds) = data
        .split_once("\n\n")
        .ok_or("no empty line between dots and folds")?;

    let dots = dots
        .split('\n')
        .map(|x| x.trim())
        .filter(|x| !x.is_empty())
        .map(|s| Ok(Dot::parse_csv(s)?))
        .collect::<Result<Vec<_>>>()?;

    let folds = folds
        .split('\n')
        .map(|x| x.trim())
        .filter(|x| !x.is_empty())
        .map(str::parse)
        .collect::<Result<Vec<_>>>()?;

    Ok(Paper { dots, folds })
}

fn part1(paper: &Paper) -> Result<usize> {
    let mut dots = make_set(&paper.dots);
    let first = paper.folds.first().ok_or("no folds")?;
    fold(&mut dots, first);
    Ok(dots.len())
}

fn part2(paper: &Paper, ctx: &mut Context) -> Result<NoAnswer> {
    let mut dots = make_set(&paper.dots);
    paper.folds.iter().for_each(|f| fold(&mut dots, f));

    let (Some(max_x), Some(max_y)) = (find_max(&dots, |dot| dot.x), find_max(&dots, |dot| dot.y))
    else {
        return Err("no dots on the paper".into());
    };

    let mut rows = Vec::new();
    for row in 0..=max_y {
        let mut line = String::new();
        for col in 0..=max_x {
            let dot = Dot::new(col, row);
            let ch = if dots.contains(&dot) { '❚' } else { ' ' };
            line.push(ch);
        }
        rows.push(line);
    }
    ctx.show(rows.join("\n"));

    Ok(NoAnswer)
}

fn fold(dots: &mut HashSet<Dot>, fold: &Fold) {
    match fold {
        Fold::Left(col) => fold_ex(
            dots,
            |dot| dot.x > *col,
            |dot| Dot::new(2 * col - dot.x, dot.y),
        ),
        Fold::Up(row) => fold_ex(
            dots,
            |dot| dot.y > *row,
            |dot| Dot::new(dot.x, 2 * row - dot.y),
        ),
    }
}

fn fold_ex(
    dots: &mut HashSet<Dot>,
    filter: impl Fn(&Dot) -> bool,
    transform: impl Fn(&Dot) -> Dot,
) {
    let new_dots = dots
        .iter()
        .filter(|dot| filter(dot))
        .map(transform)
        .collect::<Vec<_>>();
    dots.extend(new_dots.iter());
    dots.retain(|dot| !filter(dot));
}

fn find_max(dots: &HashSet<Dot>, transform: impl Fn(&Dot) -> Int) -> Option<usize> {
    dots.iter().map(transform).max()
}

fn make_set(dots: &[Dot]) -> HashSet<Dot> {
    dots.iter().copied().collect::<HashSet<_>>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_1() -> Result<()> {
        assert_eq!(part1(&example()?)?, 17);
        Ok(())
    }

    fn example() -> Result<Paper> {
        let data = "6,10
        0,14
        9,10
        0,3
        10,4
        4,11
        6,0
        6,12
        4,1
        0,13
        10,12
        3,4
        3,0
        8,4
        1,10
        2,14
        8,10
        9,0

        fold along y=7
        fold along x=5
";
        parse(data)
    }
}

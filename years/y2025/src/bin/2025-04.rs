use algo::{Grid, Point2d};
use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 4: Printing Department", parse, part1, part2)
}

type Diagram = Grid<char, usize>;

fn parse(input: &str) -> Result<Diagram> {
    Ok(input.parse()?)
}

fn part1(diagram: &Diagram) -> Result<usize> {
    Ok(reachable_positions(diagram).len())
}

fn part2(diagram: &Diagram) -> Result<usize> {
    let mut diagram = diagram.clone();
    let mut count = 0;
    loop {
        let positions = reachable_positions(&diagram);
        let len = positions.len();
        if len == 0 {
            break;
        }
        count += len;
        for p in positions {
            diagram[p] = DIAGRAM_EMPTY;
        }
    }
    Ok(count)
}

const DIAGRAM_ROLL: char = '@';
const DIAGRAM_EMPTY: char = '.';

type Position = Point2d<usize>;

fn reachable_positions(diagram: &Diagram) -> Vec<Position> {
    let is_roll = |ch: &char| *ch == DIAGRAM_ROLL;
    diagram
        .iter()
        .filter(|(_, ch)| is_roll(ch))
        .filter(|(p, _)| {
            let adjacent_rolls = diagram.neighbors_with_diagonals(*p);
            adjacent_rolls.filter(|(_, ch)| is_roll(ch)).count() < 4
        })
        .map(|(p, _)| p)
        .collect()
}

use std::collections::HashMap;

use algo::{Direction, Grid, Point2d, search::cheapest};
use launcher::{ExitCode, NoAnswer, Result};

fn main() -> ExitCode {
    launcher::run("Day 12: Unfathomable Workshop", parse, part1, part2)
}

type Input = HashMap<char, Room>;
type Output = usize;
type Point = Point2d<i32>;
type Plan = Grid<char>;
type Door = (Point, Direction);
type Ways = HashMap<(Direction, Direction), usize>;

struct Room {
    recursive: Plan,
    mundane: Plan,
}

fn parse(input: &str) -> Result<Input> {
    let blocks: Vec<String> = parsing::blocks(input)?;
    let (rooms, _) = blocks.as_chunks::<3>();
    rooms
        .iter()
        .map(|[title, recursive, mundane]| {
            let name = parsing::value(parsing::enclosed(title, "Room \"", "\":")?)?;
            let room = Room {
                recursive: recursive.parse()?,
                mundane: mundane.parse()?,
            };
            Ok((name, room))
        })
        .collect()
}

fn part1(input: &Input) -> Result<Output> {
    let expansions = 8;
    fewest_steps(input, expansions).ok_or_else(|| "there is no way through the workshop".into())
}

fn part2(_input: &Input) -> Result<NoAnswer> {
    Ok(NoAnswer)
}

fn fewest_steps(rooms: &Input, expansions: usize) -> Option<usize> {
    let workshop = 'T';
    let every_way = Direction::ALL
        .into_iter()
        .flat_map(|from| Direction::ALL.map(|to| ((from, to), 0)));
    let cells = HashMap::from([('.', every_way.collect()), ('#', Ways::new())]);
    let mundane = rooms
        .iter()
        .map(|(name, room)| (*name, ways(&room.mundane, &cells)))
        .collect();
    let deployed = (0..=expansions).fold(mundane, |parts, _| {
        rooms
            .iter()
            .map(|(name, room)| (*name, ways(&room.recursive, &parts)))
            .collect()
    });
    let through = (Direction::Left, Direction::Right);
    deployed.get(&workshop)?.get(&through).copied()
}

fn ways(plan: &Plan, parts: &HashMap<char, Ways>) -> Ways {
    let door = |side| {
        let (right, bottom) = (plan.width() - 1, plan.height() - 1);
        let point = match side {
            Direction::Up => Point::new(right / 2, 0),
            Direction::Down => Point::new(right / 2, bottom),
            Direction::Left => Point::new(0, bottom / 2),
            Direction::Right => Point::new(right, bottom / 2),
        };
        (point, side)
    };
    let neighbors = |&(point, side): &Door| {
        let inside = parts[&plan[point]]
            .iter()
            .filter(move |((entry, _), _)| *entry == side)
            .map(move |((_, exit), steps)| ((point, *exit), *steps));
        let outside = plan
            .neighbor(point, side)
            .map(|(next, _)| ((next, side.opposite()), 1));
        inside.chain(outside)
    };
    Direction::ALL
        .into_iter()
        .flat_map(|from| {
            let steps: HashMap<Door, usize> = cheapest([door(from)], neighbors).collect();
            Direction::ALL
                .into_iter()
                .filter_map(move |to| Some(((from, to), *steps.get(&door(to))?)))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_without_expansions() -> Result<()> {
        assert_eq!(fewest_steps(&make_test_input()?, 0), Some(40));
        Ok(())
    }

    #[test]
    fn example() -> Result<()> {
        assert_eq!(fewest_steps(&make_test_input()?, 8), Some(19472200));
        Ok(())
    }

    fn make_test_input() -> Result<Input> {
        parse(
            r#"Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##
"#,
        )
    }
}

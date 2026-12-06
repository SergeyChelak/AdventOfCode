use algo::{Direction, Point2d, lcm};
use launcher::{ExitCode, Result};

use std::collections::{HashSet, VecDeque};

fn main() -> ExitCode {
    launcher::run("Day 24: Blizzard Basin", parse, part1, part2)
}

type Int = i32;
type Point = Point2d<Int>;
type BlizzardState = Vec<(Point2d<Int>, Direction)>;

struct Valley {
    blizzards: BlizzardState,
    rows: Int,
    cols: Int,
}

fn parse(data: &str) -> Result<Valley> {
    let lines = data.lines().collect::<Vec<_>>();
    let rows = lines.len() as Int;
    let cols = lines.first().map_or(0, |s| s.chars().count()) as Int;
    if rows < 3 || cols < 3 {
        return Err("no room between the walls of the valley".into());
    }

    let blizzards = lines
        .iter()
        .enumerate()
        .flat_map(|(r, s)| {
            s.chars()
                .enumerate()
                .filter_map(|(c, ch)| {
                    let dir = parse_direction(ch)?;
                    Some((Point::new(c as Int, r as Int), dir))
                })
                .collect::<Vec<_>>()
        })
        .collect::<BlizzardState>();
    let is_wall = |p: &Point| p.x <= 0 || p.y <= 0 || p.x >= cols - 1 || p.y >= rows - 1;
    if let Some((p, _)) = blizzards.iter().find(|(p, _)| is_wall(p)) {
        return Err(format!("the blizzard at {},{} is not inside the walls", p.x, p.y).into());
    }
    Ok(Valley {
        blizzards,
        rows,
        cols,
    })
}

fn route(valley: &Valley) -> (Point, Point) {
    let from = Point::new(1, 0);
    let target = Point::new(valley.cols - 2, valley.rows - 1);
    (from, target)
}

fn initial_cache(valley: &Valley) -> Vec<BlizzardCache> {
    vec![BlizzardCache::with(valley.blizzards.clone())]
}

fn part1(valley: &Valley) -> Result<usize> {
    let (from, target) = route(valley);
    let mut state_cache = initial_cache(valley);
    calc_steps_ex(
        valley.rows,
        valley.cols,
        StepState::initial(from),
        target,
        &mut state_cache,
    )
    .map(|state| state.count)
    .ok_or("no path to the exit".into())
}

fn part2(valley: &Valley) -> Result<usize> {
    let (from, target) = route(valley);
    let mut state_cache = initial_cache(valley);
    let mut state = StepState::initial(from);
    state = calc_steps_ex(valley.rows, valley.cols, state, target, &mut state_cache)
        .ok_or("no path to the exit")?;
    state = calc_steps_ex(valley.rows, valley.cols, state, from, &mut state_cache)
        .ok_or("no path back to the entrance")?;
    calc_steps_ex(valley.rows, valley.cols, state, target, &mut state_cache)
        .map(|state| state.count)
        .ok_or("no path to the exit again".into())
}

#[derive(Debug, Hash, PartialEq, Eq, Clone)]
struct StepState {
    count: usize,
    state_id: usize,
    position: Point,
}

impl StepState {
    fn initial(position: Point) -> Self {
        Self {
            count: 0,
            state_id: 0,
            position,
        }
    }
}

struct BlizzardCache {
    state: BlizzardState,
    points: HashSet<Point>,
}

impl BlizzardCache {
    fn with(state: BlizzardState) -> Self {
        let points = state.iter().map(|(p, _)| *p).collect::<HashSet<_>>();
        Self { state, points }
    }
}

fn calc_steps_ex(
    rows: Int,
    cols: Int,
    initial_state: StepState,
    target: Point,
    state_cache: &mut Vec<BlizzardCache>,
) -> Option<StepState> {
    let cycle_len = lcm(rows as usize - 2, cols as usize - 2);

    let mut queue = VecDeque::new();
    let mut seen = HashSet::new();

    let from = initial_state.position;

    queue.push_front(initial_state);

    while let Some(step_state) = queue.pop_back() {
        let next_state_id = (step_state.state_id + 1) % cycle_len;
        if state_cache.len() <= next_state_id {
            let cur_state = &state_cache[step_state.state_id];
            let s = calc_next_state(&cur_state.state, rows, cols);
            state_cache.push(BlizzardCache::with(s));
        }
        let occupied = &state_cache[next_state_id].points;

        for point in Direction::all()
            .iter()
            .map(|dir| step_state.position.moved_by(dir))
            .chain([step_state.position])
        {
            let next = StepState {
                count: step_state.count + 1,
                state_id: next_state_id,
                position: point,
            };

            if point == target {
                return Some(next);
            }

            if point != from
                && (point.x <= 0 || point.y <= 0 || point.x >= cols - 1 || point.y >= rows - 1)
            {
                continue;
            }

            if occupied.contains(&point) {
                continue;
            }

            if seen.insert((point, next_state_id)) {
                queue.push_front(next);
            }
        }
    }

    None
}

fn calc_next_state(state: &BlizzardState, rows: Int, cols: Int) -> BlizzardState {
    let mut next_state = BlizzardState::new();
    for (point, dir) in state.iter() {
        let mut next_point = point.moved_by(dir);
        // wrap
        if next_point.x == 0 {
            next_point.x = cols - 2;
        }
        if next_point.x == cols - 1 {
            next_point.x = 1;
        }
        if next_point.y == 0 {
            next_point.y = rows - 2;
        }
        if next_point.y == rows - 1 {
            next_point.y = 1;
        }
        assert!(next_point.x > 0 && next_point.x < cols - 1);
        assert!(next_point.y > 0 && next_point.y < rows - 1);
        next_state.push((next_point, *dir));
    }
    next_state
}

fn parse_direction(ch: char) -> Option<Direction> {
    match ch {
        '^' => Some(Direction::Up),
        'v' => Some(Direction::Down),
        '<' => Some(Direction::Left),
        '>' => Some(Direction::Right),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_1() -> Result<()> {
        assert_eq!(part1(&example()?)?, 18);
        Ok(())
    }

    #[rustfmt::skip]
    fn example() -> Result<Valley> {
        parse(&[
            "#.######",
            "#>>.<^<#",
            "#.<..<<#",
            "#>v.><>#",
            "#<^v^^>#",
            "######.#",
        ].join("\n"))
    }
}

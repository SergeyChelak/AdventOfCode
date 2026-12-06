use algo::hyper_point::HyperPoint;
use itertools::Itertools;
use launcher::{ExitCode, Result};

use std::collections::HashSet;

fn main() -> ExitCode {
    launcher::run("Day 17: Conway Cubes", parse, part1, part2)
}

type Int = isize;
type Point = HyperPoint<Int>;
type Store = HashSet<Point>;

fn is_zero(point: &Point) -> bool {
    point.0.iter().all(|x| *x == 0)
}

fn adjacent(point: &Point, deltas: &[Point]) -> Vec<Point> {
    deltas.iter().map(|hp| point.add(hp)).collect::<Vec<_>>()
}

fn adjacent_deltas(dimension: usize) -> Vec<Point> {
    itertools::repeat_n([-1, 0, 1], dimension)
        .multi_cartesian_product()
        .map(Point::from)
        .filter(|p| !is_zero(p))
        .collect::<Vec<_>>()
}

fn simulate(deltas: &[Point], store: &Store, new_store: &mut Store) {
    let mut seen = HashSet::new();
    let mut interested = store.clone();

    while !interested.is_empty() {
        let any = interested.iter().next().cloned().expect("Unreachable");
        interested.remove(&any);
        seen.insert(any.clone());

        let is_active = store.contains(&any);
        let mut count = 0usize;

        for adj in adjacent(&any, deltas) {
            if store.contains(&adj) {
                count += 1;
            }
            if is_active && !seen.contains(&adj) {
                interested.insert(adj);
            }
        }
        match (is_active, count) {
            (true, 2) | (true, 3) | (false, 3) => {
                new_store.insert(any);
            }
            _ => {
                // no op
            }
        }
    }
}

fn parse(input: &str) -> Result<Store> {
    let mut cubes = HashSet::new();
    for (row, s) in input.lines().enumerate() {
        for (col, ch) in s.chars().enumerate() {
            let point = Point::from(vec![col as isize, row as isize]);
            if ch == '#' {
                cubes.insert(point);
            }
        }
    }
    Ok(cubes)
}

fn active_after_boot(cubes: &Store, dimension: usize) -> usize {
    assert!(dimension > 2);
    let mut store = expand_store(cubes, vec![0; dimension - 2]);
    let deltas = adjacent_deltas(dimension);

    for _ in 0..6 {
        let mut new_store = HashSet::new();
        simulate(&deltas, &store, &mut new_store);
        store = new_store;
    }
    store.len()
}

fn expand_store(cubes: &Store, values: Vec<Int>) -> Store {
    let mut store = cubes.iter().cloned().collect::<Vec<_>>();
    store.iter_mut().for_each(|x| x.expand(values.clone()));
    store.into_iter().collect::<Store>()
}

fn part1(cubes: &Store) -> Result<usize> {
    Ok(active_after_boot(cubes, 3))
}

fn part2(cubes: &Store) -> Result<usize> {
    Ok(active_after_boot(cubes, 4))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case1() -> Result<()> {
        let input = [".#.", "..#", "###"];
        let cubes = parse(&input.join("\n"))?;
        assert_eq!(part1(&cubes)?, 112);
        Ok(())
    }
}

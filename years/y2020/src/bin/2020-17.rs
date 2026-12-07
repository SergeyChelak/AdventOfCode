use algo::HyperPoint;
use itertools::Itertools;
use launcher::{ExitCode, Result};

use std::collections::HashSet;

fn main() -> ExitCode {
    launcher::run("Day 17: Conway Cubes", parse, part1, part2)
}

type Int = isize;
type Point<const N: usize> = HyperPoint<Int, N>;
type Store<const N: usize> = HashSet<Point<N>>;

fn is_zero<const N: usize>(point: &Point<N>) -> bool {
    point.0.iter().all(|x| *x == 0)
}

fn adjacent<const N: usize>(point: Point<N>, deltas: &[Point<N>]) -> Vec<Point<N>> {
    deltas.iter().map(|hp| point + *hp).collect::<Vec<_>>()
}

fn adjacent_deltas<const N: usize>() -> Vec<Point<N>> {
    itertools::repeat_n([-1, 0, 1], N)
        .multi_cartesian_product()
        .filter_map(|delta| Point::try_from(delta).ok())
        .filter(|p| !is_zero(p))
        .collect::<Vec<_>>()
}

fn simulate<const N: usize>(deltas: &[Point<N>], store: &Store<N>, new_store: &mut Store<N>) {
    let mut seen = HashSet::new();
    let mut interested = store.clone();

    while !interested.is_empty() {
        let any = interested.iter().next().copied().expect("Unreachable");
        interested.remove(&any);
        seen.insert(any);

        let is_active = store.contains(&any);
        let mut count = 0usize;

        for adj in adjacent(any, deltas) {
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

/// The active cubes of the flat slice the input shows.
fn parse(input: &str) -> Result<Store<2>> {
    let mut cubes = HashSet::new();
    for (row, s) in input.lines().enumerate() {
        for (col, ch) in s.chars().enumerate() {
            let point = Point::from([col as isize, row as isize]);
            if ch == '#' {
                cubes.insert(point);
            }
        }
    }
    Ok(cubes)
}

/// Boots the cubes in a space of `N` dimensions.
fn active_after_boot<const N: usize>(cubes: &Store<2>) -> usize {
    const { assert!(N > 2) };
    let mut store = expand_store::<N>(cubes);
    let deltas = adjacent_deltas::<N>();

    for _ in 0..6 {
        let mut new_store = HashSet::new();
        simulate(&deltas, &store, &mut new_store);
        store = new_store;
    }
    store.len()
}

/// The cubes of the flat slice as points of a space with more dimensions: the new coordinates are zero.
fn expand_store<const N: usize>(cubes: &Store<2>) -> Store<N> {
    let expanded = |cube: &Point<2>| {
        HyperPoint(std::array::from_fn(|axis| {
            cube.0.get(axis).copied().unwrap_or(0)
        }))
    };
    cubes.iter().map(expanded).collect()
}

fn part1(cubes: &Store<2>) -> Result<usize> {
    Ok(active_after_boot::<3>(cubes))
}

fn part2(cubes: &Store<2>) -> Result<usize> {
    Ok(active_after_boot::<4>(cubes))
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

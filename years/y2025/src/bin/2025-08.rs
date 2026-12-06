use algo::hyper_point::HyperPoint;
use launcher::{ExitCode, Result};

use std::collections::HashMap;

fn main() -> ExitCode {
    launcher::run("Day 8: Playground", parse, part1, part2)
}

type Int = isize;
type Point = HyperPoint<Int>;

fn dist_sqr(first: &Point, second: &Point) -> usize {
    assert_eq!(first.dimension(), second.dimension());
    first
        .0
        .iter()
        .zip(second.0.iter())
        .map(|(a, b)| a.abs_diff(*b).pow(2))
        .sum()
}

fn parse(input: &str) -> Result<Vec<Point>> {
    let points = input
        .lines()
        .map(Point::from_csv)
        .collect::<std::result::Result<Vec<_>, _>>()?;
    if points
        .windows(2)
        .any(|w| w[0].dimension() != w[1].dimension())
    {
        return Err("points of different dimensions".into());
    }
    Ok(points)
}

fn part1(points: &[Point]) -> Result<usize> {
    Ok(largest_chains_product(points, 1000))
}

/// Makes the given number of connections and multiplies the sizes of the three largest chains.
fn largest_chains_product(points: &[Point], connections: usize) -> usize {
    let mut engine = Engine::with(points);
    for _ in 0..connections {
        _ = engine.make_connection();
    }

    // calc chain's sizes
    let mut size_map = HashMap::new();
    engine.chain_mapping.iter().for_each(|x| {
        let entry = size_map.entry(*x).or_insert(0usize);
        *entry += 1;
    });
    let mut arr = size_map.values().collect::<Vec<_>>();
    arr.sort();
    arr.into_iter().rev().take(3).product::<usize>()
}

fn part2(points: &[Point]) -> Result<Int> {
    let mut engine = Engine::with(points);
    let (mut first, mut second) = (0usize, 0usize);
    while let Some(value) = engine.make_connection() {
        first = value.first;
        second = value.second;

        let mut iter = engine.chain_mapping.iter();
        let first = iter.next().expect("Chain map shouldn't be empty");
        if iter.all(|val| val == first) {
            break;
        }
    }
    if first == second {
        return Err("less than two points".into());
    }
    let p1 = &points[first];
    let p2 = &points[second];
    Ok(p1.0[0] * p2.0[0])
}

struct Engine {
    chain_mapping: Vec<usize>,
    distances: Vec<DistanceData>,
}

impl Engine {
    fn with(points: &[Point]) -> Self {
        let chain_mapping = (0..points.len()).collect::<Vec<_>>();
        let distances = Self::precalculate_distances(points);
        Self {
            chain_mapping,
            distances,
        }
    }

    fn precalculate_distances(points: &[Point]) -> Vec<DistanceData> {
        let mut array = Vec::new();
        for (i, first) in points.iter().enumerate() {
            for (j, second) in points.iter().enumerate().skip(i + 1) {
                let distance = dist_sqr(first, second);
                let data = DistanceData {
                    first: i,
                    second: j,
                    distance,
                };
                array.push(data);
            }
        }
        array.sort_by_key(|val| val.distance);
        array.into_iter().rev().collect()
    }

    fn make_connection(&mut self) -> Option<DistanceData> {
        let data = self.distances.pop()?;
        // merge chains
        let chain_1 = self.chain_mapping[data.first];
        let chain_2 = self.chain_mapping[data.second];
        self.chain_mapping
            .iter_mut()
            .filter(|x| **x == chain_2)
            .for_each(|x| *x = chain_1);
        Some(data)
    }
}

#[derive(Debug)]
struct DistanceData {
    first: usize,
    second: usize,
    distance: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_1() -> Result<()> {
        assert_eq!(largest_chains_product(&example()?, 10), 40);
        Ok(())
    }

    #[test]
    fn case_2() -> Result<()> {
        assert_eq!(part2(&example()?)?, 25272);
        Ok(())
    }

    fn example() -> Result<Vec<Point>> {
        let input = [
            "162,817,812",
            "57,618,57",
            "906,360,560",
            "592,479,940",
            "352,342,300",
            "466,668,158",
            "542,29,236",
            "431,825,988",
            "739,650,466",
            "52,470,668",
            "216,146,977",
            "819,987,18",
            "117,168,530",
            "805,96,715",
            "346,949,466",
            "970,615,88",
            "941,993,340",
            "862,61,35",
            "984,92,344",
            "425,690,689",
        ];
        parse(&input.join("\n"))
    }
}

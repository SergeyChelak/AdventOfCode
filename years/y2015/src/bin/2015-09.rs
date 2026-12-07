use indexmap::IndexSet;
use itertools::Itertools;
use launcher::{ExitCode, Result};

use std::collections::HashMap;

fn main() -> ExitCode {
    launcher::run("Day 9: All in a Single Night", parse, part1, part2)
}

struct Distance(String, String, usize);
type Graph = HashMap<(usize, usize), usize>;

struct Locations {
    cities_count: usize,
    graph: Graph,
}

fn parse(input: &str) -> Result<Locations> {
    let distances = parsing::lines_with(input, parse_line)?;
    let mut cities = IndexSet::new();
    let mut graph = Graph::new();
    for dist in distances {
        let from = cities.insert_full(dist.0).0;
        let to = cities.insert_full(dist.1).0;
        graph.insert((from, to), dist.2);
        graph.insert((to, from), dist.2);
    }
    if cities.is_empty() {
        return Err("no distances between cities".into());
    }
    Ok(Locations {
        cities_count: cities.len(),
        graph,
    })
}

fn parse_line(s: &str) -> Result<Distance> {
    let (cities, weight) = parsing::pair(s, " = ")?;
    let (from, to) = parsing::pair(cities, " to ")?;
    let weight = parsing::value(weight)?;
    Ok(Distance(from.to_string(), to.to_string(), weight))
}

fn calc_distance(graph: &Graph, nums: &[usize]) -> Option<usize> {
    let mut sum = 0usize;
    for i in 0..nums.len() - 1 {
        let dist = graph.get(&(nums[i], nums[i + 1]))?;
        sum += dist;
    }
    Some(sum)
}

fn find_path(locations: &Locations, best: fn(usize, usize) -> usize) -> Result<usize> {
    let cities = locations.cities_count;
    let distance = (0..cities)
        .permutations(cities)
        .filter_map(|v| calc_distance(&locations.graph, &v))
        .reduce(best);

    distance.ok_or("no route visits every city".into())
}

fn part1(locations: &Locations) -> Result<usize> {
    find_path(locations, usize::min)
}

fn part2(locations: &Locations) -> Result<usize> {
    find_path(locations, usize::max)
}

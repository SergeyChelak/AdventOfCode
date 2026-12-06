use algo::{Permutable, String2IdMapper, bigger_option, less_option};
use launcher::{ExitCode, Result};

use std::collections::HashMap;

fn main() -> ExitCode {
    launcher::run("Day 9: All in a Single Night", parse, part1, part2)
}

struct Distance(String, String, usize);
type Graph = HashMap<(usize, usize), usize>;
type Criteria = dyn Fn(&Option<usize>, &Option<usize>) -> Option<usize>;

struct Locations {
    cities_count: usize,
    graph: Graph,
}

fn parse(input: &str) -> Result<Locations> {
    let distances = input
        .lines()
        .map(parse_line)
        .collect::<Result<Vec<Distance>>>()?;
    let mut cities = String2IdMapper::new();
    let mut graph = Graph::new();
    for dist in distances {
        let from = cities.get_id(&dist.0);
        let to = cities.get_id(&dist.1);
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
    let unknown = || format!("unknown distance `{s}`");
    let equation = s.split(" = ").collect::<Vec<&str>>();
    let [cities, weight] = equation[..] else {
        return Err(unknown().into());
    };
    let weight = weight
        .parse::<usize>()
        .map_err(|_| format!("integer value expected after = in `{s}`"))?;
    let cities = cities.split(" to ").collect::<Vec<&str>>();
    let [from, to] = cities[..] else {
        return Err(unknown().into());
    };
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

#[allow(clippy::needless_range_loop)]
fn find_path(locations: &Locations, criteria: &Criteria) -> Result<usize> {
    let mut order = vec![0usize; locations.cities_count];
    for i in 0..locations.cities_count {
        order[i] = i;
    }
    let distance = order
        .permut_iter()
        .map(|v| calc_distance(&locations.graph, &v))
        .fold(None, |acc, val| criteria(&acc, &val));

    distance.ok_or("no route visits every city".into())
}

fn part1(locations: &Locations) -> Result<usize> {
    find_path(locations, &less_option)
}

fn part2(locations: &Locations) -> Result<usize> {
    find_path(locations, &bigger_option)
}

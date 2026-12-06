use launcher::{ExitCode, Result};
use regex::Regex;

use std::collections::{HashMap, VecDeque};

fn main() -> ExitCode {
    launcher::run("Day 16: Proboscidea Volcanium", parse, part1, part2)
}

type Int = isize;

struct Valve {
    name: String,
    rate: Int,
    connections: Vec<String>,
}

type Graph = HashMap<String, Valve>;

fn parse(data: &str) -> Result<Graph> {
    let re = Regex::new(r"Valve ([A-Z]{2}) has flow rate=(\d+); tunnels? leads? to valves? (.+)")
        .expect("Failed to build regex");
    let mut graph = Graph::new();
    for line in data.lines() {
        let unknown = || format!("unknown valve `{line}`");
        let captures = re.captures(line).ok_or_else(unknown)?;
        let name = captures[1].to_string();
        let rate = captures[2].parse::<Int>().map_err(|_| unknown())?;
        let connections = captures[3]
            .split(", ")
            .map(|x| x.to_string())
            .collect::<Vec<_>>();

        let valve = Valve {
            name: name.clone(),
            rate,
            connections,
        };
        graph.insert(name, valve);
    }
    Ok(graph)
}

fn solve(graph: &Graph, time: Int) -> Result<Memo<'_>> {
    if graph.len() > 64 {
        return Err("more than 64 valves".into());
    }
    let distances = calculate_distances(graph);

    let active_valves = graph
        .values()
        .filter(|x| x.rate > 0)
        .map(|x| x.name.as_str())
        .collect::<Vec<_>>();

    let state = State {
        valve: "AA",
        time_left: time,
        opened_bitmap: 0,
        current_pressure: 0,
    };

    let mut memo = Memo::new();
    most_pressure(state, &active_valves, graph, &distances, &mut memo)?;
    Ok(memo)
}

fn part1(graph: &Graph) -> Result<Int> {
    let memo = solve(graph, 30)?;
    memo.values()
        .max()
        .copied()
        .ok_or("no pressure to release".into())
}

fn part2(graph: &Graph) -> Result<Int> {
    let arr = solve(graph, 26)?.into_iter().collect::<Vec<_>>();

    let mut max_total = 0;
    for (i, first) in arr.iter().enumerate() {
        for second in arr.iter().skip(i + 1) {
            let (mask_f, pressure_f) = first;
            let (mask_s, pressure_s) = second;
            if (mask_f & mask_s) == 0 {
                max_total = max_total.max(pressure_f + pressure_s);
            }
        }
    }

    Ok(max_total)
}

type DistanceMap<'l> = HashMap<(&'l str, &'l str), Int>;

fn calculate_distances<'l>(graph: &'l Graph) -> DistanceMap<'l> {
    let mut distances = DistanceMap::new();

    for start in graph.keys().map(|x| x.as_str()) {
        let mut queue = VecDeque::new();
        queue.push_back((start, 0));

        while let Some((name, distance)) = queue.pop_back() {
            let Some(info) = graph.get(name) else {
                continue;
            };
            let key = (start, name);
            if distances.contains_key(&key) {
                continue;
            }
            distances.insert(key, distance);

            for adj in info.connections.iter().map(|x| x.as_str()) {
                if distances.contains_key(&(start, adj)) {
                    continue;
                }
                queue.push_front((adj, distance + 1));
            }
        }
    }
    distances
}

#[derive(Debug, Hash, PartialEq, Eq)]
struct State<'l> {
    valve: &'l str,
    time_left: Int,
    current_pressure: Int,
    opened_bitmap: u64,
}

type Memo<'l> = HashMap<u64, Int>;

fn most_pressure<'l>(
    state: State<'l>,
    valves: &'l [&str],
    graph: &'l Graph,
    distances: &'l DistanceMap,
    memo: &mut Memo<'l>,
) -> Result<()> {
    let entry = memo.entry(state.opened_bitmap).or_default();

    if state.current_pressure > *entry {
        *entry = state.current_pressure;
    }

    for (bit, target) in valves
        .iter()
        .enumerate()
        .map(|(i, x)| (1 << i, x))
        .filter(|(bit, _)| state.opened_bitmap & bit == 0)
    {
        let dist = *distances
            .get(&(state.valve, target))
            .ok_or_else(|| format!("no way from valve {} to valve {target}", state.valve))?;
        let remaining_time = state.time_left - dist - 1;
        if remaining_time <= 0 {
            continue;
        }
        let flow = graph.get(*target).unwrap().rate * remaining_time;

        let next_state = State {
            valve: target,
            time_left: remaining_time,
            opened_bitmap: state.opened_bitmap | bit,
            current_pressure: state.current_pressure + flow,
        };

        most_pressure(next_state, valves, graph, distances, memo)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_1() -> Result<()> {
        assert_eq!(part1(&example()?)?, 1651);
        Ok(())
    }

    #[test]
    fn case_2() -> Result<()> {
        assert_eq!(part2(&example()?)?, 1707);
        Ok(())
    }

    fn example() -> Result<Graph> {
        let lines = [
            "Valve AA has flow rate=0; tunnels lead to valves DD, II, BB",
            "Valve BB has flow rate=13; tunnels lead to valves CC, AA",
            "Valve CC has flow rate=2; tunnels lead to valves DD, BB",
            "Valve DD has flow rate=20; tunnels lead to valves CC, AA, EE",
            "Valve EE has flow rate=3; tunnels lead to valves FF, DD",
            "Valve FF has flow rate=0; tunnels lead to valves EE, GG",
            "Valve GG has flow rate=0; tunnels lead to valves FF, HH",
            "Valve HH has flow rate=22; tunnel leads to valve GG",
            "Valve II has flow rate=0; tunnels lead to valves AA, JJ",
            "Valve JJ has flow rate=21; tunnel leads to valve II",
        ];
        parse(&lines.join("\n"))
    }
}

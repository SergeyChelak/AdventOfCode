use algo::search;
use launcher::{ExitCode, Result};

use std::collections::HashSet;

fn main() -> ExitCode {
    launcher::run("Day 12: Digital Plumber", parse, part1, part2)
}

type Graph = Vec<Vec<bool>>;

fn parse(input: &str) -> Result<Graph> {
    let lines = input.lines().collect::<Vec<_>>();
    let count = lines.len();
    if count == 0 {
        return Err("no programs".into());
    }
    let mut graph = vec![vec![false; count]; count];
    for line in lines {
        let (node, connections) = parse_line(line)?;
        for elem in connections {
            if node >= count || elem >= count {
                return Err(format!("unknown program in `{line}`").into());
            }
            graph[node][elem] = true;
            graph[elem][node] = true;
        }
    }
    Ok(graph)
}

fn parse_line(s: &str) -> Result<(usize, Vec<usize>)> {
    let (node, connections) = s
        .split_once(" <-> ")
        .ok_or_else(|| format!("items should be separated with <-> in `{s}`"))?;
    let node = node
        .parse::<usize>()
        .map_err(|_| format!("integer expected as node number in `{s}`"))?;
    let connections = connections
        .split(", ")
        .map(|x| {
            x.parse::<usize>()
                .map_err(|_| format!("integer expected as connected node number in `{s}`"))
        })
        .collect::<std::result::Result<Vec<usize>, _>>()?;
    Ok((node, connections))
}

fn group(graph: &Graph, node: usize) -> Vec<usize> {
    let connected = |from: &usize| {
        let nodes = graph[*from].iter().enumerate();
        nodes
            .filter(|(_, is_connected)| **is_connected)
            .map(|(to, _)| to)
    };
    let nodes = search::reachable([node], connected);
    nodes.map(|(node, _)| node).collect()
}

fn part1(graph: &Graph) -> Result<usize> {
    Ok(group(graph, 0).len())
}

fn part2(graph: &Graph) -> Result<usize> {
    let size = graph.len();
    let mut visited: HashSet<usize> = HashSet::new();
    let mut count = 0;
    for i in 0..size {
        if visited.contains(&i) {
            continue;
        }
        visited.extend(group(graph, i));
        count += 1;
    }
    Ok(count)
}

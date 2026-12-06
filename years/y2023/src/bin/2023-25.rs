use launcher::{ExitCode, NoAnswer, Result};

use std::collections::{HashMap, HashSet, VecDeque};

fn main() -> ExitCode {
    launcher::run("Day 25: Snowverload", parse, part1, part2)
}

type Graph = HashMap<String, HashSet<String>>;

fn parse(input: &str) -> Result<Graph> {
    let mut graph = Graph::new();
    for line in input.lines() {
        let (v, adj) = line
            .split_once(": ")
            .ok_or_else(|| format!("unknown component `{line}`"))?;
        let adj = adj.split(' ').collect::<Vec<_>>();
        for item in adj {
            {
                let entry = graph.entry(v.to_string()).or_default();
                entry.insert(item.to_string());
            }
            {
                let entry = graph.entry(item.to_string()).or_default();
                entry.insert(v.to_string());
            }
        }
    }
    Ok(graph)
}

fn part1(graph: &Graph) -> Result<usize> {
    let adjacent = adjacency(graph);
    let total = adjacent.len();
    (1..total)
        .find_map(|target| group_size(&adjacent, 0, target))
        .map(|size| size * (total - size))
        .ok_or("no three wires divide the components into two groups".into())
}

/// The last day of the year has one part.
fn part2(_: &Graph) -> Result<NoAnswer> {
    Ok(NoAnswer)
}

const CUT_SIZE: usize = 3;

/// A wire with a direction: a path goes along it from the first component to the second.
type Wire = (usize, usize);

/// Adjacency lists over component indices; components are numbered in name order.
fn adjacency(graph: &Graph) -> Vec<Vec<usize>> {
    let mut names = graph.keys().collect::<Vec<_>>();
    names.sort();
    let ids = names
        .iter()
        .enumerate()
        .map(|(id, name)| (*name, id))
        .collect::<HashMap<_, _>>();
    names
        .iter()
        .map(|name| {
            let mut others = graph[*name].iter().map(|x| ids[x]).collect::<Vec<_>>();
            others.sort();
            others
        })
        .collect()
}

/// Size of the group of `source`, if exactly `CUT_SIZE` wires separate it from `target`.
///
/// Menger's theorem: the least number of wires whose removal separates two components
/// equals the greatest number of paths between them that share no wire. So paths are laid
/// one by one. If `CUT_SIZE` paths exist and one more does not, every wire of the cut is
/// taken by a path, and what is still reachable from `source` is its group.
fn group_size(adjacent: &[Vec<usize>], source: usize, target: usize) -> Option<usize> {
    let mut used = HashSet::<Wire>::new();
    for _ in 0..CUT_SIZE {
        let entered_from = reach(adjacent, &used, source);
        let mut vertex = target;
        while vertex != source {
            let previous = entered_from[vertex]?;
            // going against an earlier path takes that path off the wire
            if !used.remove(&(vertex, previous)) {
                used.insert((previous, vertex));
            }
            vertex = previous;
        }
    }
    let entered_from = reach(adjacent, &used, source);
    match entered_from[target] {
        Some(_) => None,
        None => Some(entered_from.iter().flatten().count()),
    }
}

/// Breadth-first search along the wires that are free in the direction of travel.
/// For every reached component gives the one it was entered from (the start: itself).
fn reach(adjacent: &[Vec<usize>], used: &HashSet<Wire>, start: usize) -> Vec<Option<usize>> {
    let mut entered_from = vec![None; adjacent.len()];
    entered_from[start] = Some(start);
    let mut queue = VecDeque::from([start]);
    while let Some(vertex) = queue.pop_front() {
        for next in adjacent[vertex].iter() {
            if entered_from[*next].is_none() && !used.contains(&(vertex, *next)) {
                entered_from[*next] = Some(vertex);
                queue.push_back(*next);
            }
        }
    }
    entered_from
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex() -> Result<()> {
        let lines = [
            "jqt: rhn xhk nvd",
            "rsh: frs pzl lsr",
            "xhk: hfx",
            "cmg: qnr nvd lhk bvb",
            "rhn: xhk bvb hfx",
            "bvb: xhk hfx",
            "pzl: lsr hfx nvd",
            "qnr: nvd",
            "ntq: jqt hfx bvb xhk",
            "nvd: lhk",
            "lsr: lhk",
            "rzs: qnr cmg lsr rsh",
            "frs: qnr lhk lsr",
        ];
        let graph = parse(&lines.join("\n"))?;
        assert_eq!(part1(&graph)?, 54);
        Ok(())
    }
}

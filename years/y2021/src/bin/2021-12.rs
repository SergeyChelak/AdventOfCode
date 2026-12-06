use launcher::{ExitCode, Result};

use std::collections::HashMap;

fn main() -> ExitCode {
    launcher::run("Day 12: Passage Pathing", parse, part1, part2)
}

type Graph = HashMap<String, Vec<String>>;

const START: &str = "start";
const END: &str = "end";

fn parse(input: &str) -> Result<Graph> {
    let mut graph = Graph::new();
    let insert = |graph: &mut Graph, from: &str, to: &str| {
        let entry = graph.entry(from.to_string()).or_default();
        entry.push(to.to_string());
    };
    let is_big = |name: &str| name != name.to_lowercase();

    for line in input.lines() {
        let (from, to) = line
            .trim()
            .split_once('-')
            .ok_or_else(|| format!("invalid link format: `{line}`"))?;
        // visits of big caves are not counted: a walk between two of them would never end
        if is_big(from) && is_big(to) {
            return Err(format!("big caves are linked to each other: `{line}`").into());
        }
        insert(&mut graph, from, to);
        insert(&mut graph, to, from);
    }
    Ok(graph)
}

fn calculate<'a>(graph: &'a Graph, can_visit: impl Fn(&'a str, &Visits<'a>) -> bool) -> usize {
    let mut count = 0;
    let mut visits = setup_minor_visits(graph);
    paths_count(graph, START, END, &mut count, &can_visit, &mut visits);
    count
}

fn part1(graph: &Graph) -> Result<usize> {
    Ok(calculate(graph, |name, visits| {
        let Some(entry) = visits.get(name) else {
            return true;
        };
        *entry == 0
    }))
}

fn part2(graph: &Graph) -> Result<usize> {
    Ok(calculate(graph, |name, visits| {
        let Some(times) = visits.get(name) else {
            return true;
        };
        if *times == 0 {
            return true;
        }
        if name == START {
            return false;
        }
        if name == END {
            return true;
        }
        visits.values().all(|x| *x < 2)
    }))
}

type Visits<'l> = HashMap<&'l str, usize>;

fn setup_minor_visits<'l>(graph: &'l Graph) -> Visits<'l> {
    let mut visits = Visits::new();
    for node in graph.keys() {
        let key = node.as_str();
        if key == key.to_lowercase() {
            visits.insert(key, 0);
        }
    }
    visits
}

fn paths_count<'a>(
    graph: &'a Graph,
    current: &'a str,
    target: &str,
    count: &mut usize,
    can_visit: &impl Fn(&'a str, &Visits<'a>) -> bool,
    visits: &mut Visits<'a>,
) {
    if current == target {
        *count += 1;
        return;
    }
    let Some(nodes) = graph.get(current) else {
        return;
    };

    visits.entry(current).and_modify(|val| *val += 1);

    for node in nodes.iter() {
        let name = node.as_str();
        if !can_visit(name, visits) {
            continue;
        }
        paths_count(graph, name, target, count, can_visit, visits);
    }

    visits.entry(current).and_modify(|val| *val -= 1);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case2() -> Result<()> {
        assert_eq!(part2(&example()?)?, 36);
        Ok(())
    }

    #[test]
    fn case1() -> Result<()> {
        assert_eq!(part1(&example()?)?, 10);
        Ok(())
    }

    fn example() -> Result<Graph> {
        #[rustfmt::skip]
        let lines = [
            "start-A",
            "start-b",
            "A-c",
            "A-b",
            "b-d",
            "A-end",
            "b-end",
        ];
        parse(&lines.join("\n"))
    }
}

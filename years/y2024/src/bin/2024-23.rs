use launcher::{ExitCode, Result};

use std::collections::{HashMap, HashSet};

fn main() -> ExitCode {
    launcher::run("Day 23: LAN Party", parse, part1, part2)
}

type StringPair = (String, String);

fn parse(input: &str) -> Result<Vec<StringPair>> {
    input
        .lines()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|s| {
            let (a, b) = s
                .split_once("-")
                .ok_or_else(|| format!("unknown connection `{s}`"))?;
            Ok((a.to_string(), b.to_string()))
        })
        .collect()
}

fn part1(connections: &[StringPair]) -> Result<usize> {
    let map = make_connection_map(connections);
    let mut output = HashSet::new();
    for (key, val) in map.iter() {
        if !key.starts_with('t') {
            continue;
        }
        if val.len() < 2 {
            continue;
        }
        for b in val {
            for c in val {
                if b == c {
                    continue;
                }
                if check_triple(&map, key, b, c) {
                    let mut arr = vec![key.to_string(), b.to_string(), c.to_string()];
                    arr.sort();
                    output.insert(arr);
                }
            }
        }
    }
    Ok(output.len())
}

fn part2(connections: &[StringPair]) -> Result<String> {
    let map = make_connection_map(connections);
    Ok(find_largest_set(&map))
}

type ConnectionMap = HashMap<String, HashSet<String>>;

fn find_largest_set(map: &ConnectionMap) -> String {
    let keys = map.keys().cloned().collect::<Vec<_>>();
    let mut candidates = map
        .keys()
        .map(|x| vec![x.to_string()])
        .collect::<HashSet<_>>();
    let mut best = String::new();
    while !candidates.is_empty() {
        let mut next = HashSet::new();
        for candidate in &candidates {
            for key in &keys {
                if candidate.contains(key) {
                    continue;
                }
                let is_valid = candidate
                    .iter()
                    .all(|node| map.get(node).expect("Shouldn't be empty").contains(key));
                if is_valid {
                    let mut tmp = candidate.clone();
                    tmp.push(key.clone());
                    tmp.sort();
                    next.insert(tmp);
                }
            }
        }
        if let Some(arr) = next.iter().next() {
            best = arr.join(",");
        }
        candidates = next;
    }
    best
}

fn check_triple(map: &ConnectionMap, a: &str, b: &str, c: &str) -> bool {
    let check = |a: &str, b: &str, c: &str| -> bool {
        let Some(a_set) = map.get(a) else {
            return false;
        };
        a_set.contains(b) && a_set.contains(c)
    };

    check(a, b, c) && check(b, a, c) && check(c, a, b)
}

fn make_connection_map(input: &[StringPair]) -> ConnectionMap {
    let mut map = ConnectionMap::new();
    for (first, second) in input {
        let entry = map.entry(first.clone()).or_default();
        entry.insert(second.clone());
        let entry = map.entry(second.clone()).or_default();
        entry.insert(first.clone());
    }
    map
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_1() -> Result<()> {
        let connections = example()?;
        assert_eq!(part1(&connections)?, 7);
        Ok(())
    }

    #[test]
    fn case_2() -> Result<()> {
        let connections = example()?;
        assert_eq!(part2(&connections)?, "co,de,ka,ta");
        Ok(())
    }

    fn example() -> Result<Vec<StringPair>> {
        let lines = [
            "kh-tc", "qp-kh", "de-cg", "ka-co", "yn-aq", "qp-ub", "cg-tb", "vc-aq", "tb-ka",
            "wh-tc", "yn-cg", "kh-ub", "ta-co", "de-co", "tc-td", "tb-wq", "wh-td", "ta-ka",
            "td-qp", "aq-cg", "wq-ub", "ub-vc", "de-ta", "wq-aq", "wq-vc", "wh-yn", "ka-de",
            "kh-ta", "co-tc", "wh-qp", "tb-vc", "td-yn",
        ];
        parse(&lines.join("\n"))
    }
}

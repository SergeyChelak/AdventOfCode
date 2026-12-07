use algo::UnweightedGraph;
use launcher::{ExitCode, Result};

use std::collections::HashMap;

fn main() -> ExitCode {
    launcher::run("Day 11: Reactor", parse, part1, part2)
}

type Connections = UnweightedGraph<String>;

fn parse(input: &str) -> Result<Connections> {
    let mut connections = Connections::new();
    for (device, outputs) in parsing::lines_with(input, parse_line)? {
        for output in outputs {
            connections.add_directed_edge(device.clone(), output);
        }
    }
    Ok(connections)
}

fn parse_line(line: &str) -> Result<(String, Vec<String>)> {
    let (key, value) = parsing::pair(line, ':')?;
    let values = value
        .split_whitespace()
        .map(|s| s.to_string())
        .collect::<Vec<_>>();
    Ok((key.to_string(), values))
}

fn part1(connections: &Connections) -> Result<usize> {
    Ok(paths_count(connections, "you", "out", &mut HashMap::new()))
}

fn part2(connections: &Connections) -> Result<usize> {
    let (first_device, second_device, intermediate) = [("fft", "dac"), ("dac", "fft")]
        .into_iter()
        .find_map(|(first, second)| {
            let value = paths_count(connections, first, second, &mut HashMap::new());
            (value > 0).then_some((first, second, value))
        })
        .ok_or("no path between fft and dac")?;
    let begin = paths_count(connections, "svr", first_device, &mut HashMap::new());
    let end = paths_count(connections, second_device, "out", &mut HashMap::new());

    Ok(begin * intermediate * end)
}

fn paths_count(
    connections: &Connections,
    device: &str,
    destination: &str,
    memo: &mut HashMap<String, usize>,
) -> usize {
    if device == destination {
        return 1;
    }
    if let Some(count) = memo.get(device) {
        return *count;
    }
    let Some(devices) = connections.neighbors(device) else {
        return 0;
    };
    let count = devices
        .iter()
        .map(|other| paths_count(connections, other, destination, memo))
        .sum::<usize>();
    memo.insert(device.to_string(), count);
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_2() -> Result<()> {
        let lines = [
            "svr: aaa bbb",
            "aaa: fft",
            "fft: ccc",
            "bbb: tty",
            "tty: ccc",
            "ccc: ddd eee",
            "ddd: hub",
            "hub: fff",
            "eee: dac",
            "dac: fff",
            "fff: ggg hhh",
            "ggg: out",
            "hhh: out",
        ];
        let connections = parse(&lines.join("\n"))?;
        assert_eq!(part2(&connections)?, 2);
        Ok(())
    }
}

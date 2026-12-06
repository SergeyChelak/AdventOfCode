use algo::{Permutable, String2IdMapper, bigger_option};
use launcher::{ExitCode, Result};

use std::collections::HashMap;

fn main() -> ExitCode {
    launcher::run("Day 13: Knights of the Dinner Table", parse, part1, part2)
}

type Graph = HashMap<(usize, usize), i32>;

struct Helper {
    graph: Graph,
    count: usize,
}

impl Helper {
    #[allow(clippy::needless_range_loop)]
    fn calculate(&self) -> Result<i32> {
        let mut arr: Vec<usize> = vec![0; self.count];
        for i in 0..self.count {
            arr[i] = i;
        }
        let val = arr
            .permut_iter()
            .map(|v| self.fit(&v))
            .fold(None, |acc, v| bigger_option(&acc, &v));
        val.ok_or("no seating arrangement is possible".into())
    }

    fn fit(&self, order: &[usize]) -> Option<i32> {
        let mut sum = 0i32;
        let n = order.len();
        for i in 0..n {
            let prev_idx = if i > 0 { i - 1 } else { n - 1 };
            let prev = (order[i], order[prev_idx]);
            let next = (order[i], order[(i + 1) % n]);
            if let (Some(val1), Some(val2)) = (self.graph.get(&prev), self.graph.get(&next)) {
                sum += val1 + val2;
            } else {
                return None;
            }
        }
        Some(sum)
    }
}

struct Guests {
    graph: Graph,
    count: usize,
}

fn parse(input: &str) -> Result<Guests> {
    let mut graph = Graph::new();
    let mut id_mapper = String2IdMapper::new();
    for line in input.lines() {
        let (name_from, name_to, value) = parse_line(line)?;
        let from = id_mapper.get_id(&name_from);
        let to = id_mapper.get_id(&name_to);
        graph.insert((from, to), value);
    }
    Ok(Guests {
        graph,
        count: id_mapper.len(),
    })
}

fn parse_line(line: &str) -> Result<(String, String, i32)> {
    let unknown = || format!("unknown happiness change `{line}`");
    let sentence = line.strip_suffix('.').ok_or_else(unknown)?;
    let arr = sentence.split(' ').collect::<Vec<&str>>();
    if arr.len() < 4 {
        return Err(unknown().into());
    }
    let from = arr[0].to_string();
    let to = arr[arr.len() - 1].to_string();
    let sign = if arr[2] == "lose" { -1 } else { 1 };
    let value = arr[3]
        .parse::<i32>()
        .map_err(|_| format!("integer value is expected in `{line}`"))?;
    Ok((from, to, sign * value))
}

fn part1(guests: &Guests) -> Result<i32> {
    Helper {
        graph: guests.graph.clone(),
        count: guests.count,
    }
    .calculate()
}

fn part2(guests: &Guests) -> Result<i32> {
    let mut graph = guests.graph.clone();
    let my_id = guests.count;
    for i in 0..my_id {
        graph.insert((my_id, i), 0);
        graph.insert((i, my_id), 0);
    }
    let count = my_id + 1;
    Helper { graph, count }.calculate()
}

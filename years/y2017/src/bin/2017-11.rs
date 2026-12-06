use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 11: Hex Ed", parse, part1, part2)
}

#[derive(Clone, Copy)]
enum Edge {
    North = 0,
    NorthEast,
    SouthEast,
    South,
    SouthWest,
    NorthWest,
}

impl Edge {
    fn with_str(s: &str) -> Result<Self> {
        let edge = match s {
            "n" => Self::North,
            "ne" => Self::NorthEast,
            "se" => Self::SouthEast,
            "s" => Self::South,
            "sw" => Self::SouthWest,
            "nw" => Self::NorthWest,
            _ => return Err(format!("unexpected step `{s}`").into()),
        };
        Ok(edge)
    }
}

struct Container {
    edge_a: Edge,
    edge_b: Edge,
    delta_edge: Option<Edge>,
}

fn distance(steps: &[Edge]) -> usize {
    let mut arr = [0usize; 6];
    steps.iter().for_each(|edge| {
        arr[*edge as usize] += 1;
    });
    let mut sum = arr.iter().sum();
    loop {
        [
            Container {
                edge_a: Edge::North,
                edge_b: Edge::South,
                delta_edge: None,
            },
            Container {
                edge_a: Edge::NorthEast,
                edge_b: Edge::SouthWest,
                delta_edge: None,
            },
            Container {
                edge_a: Edge::SouthEast,
                edge_b: Edge::NorthWest,
                delta_edge: None,
            },
            Container {
                edge_a: Edge::NorthWest,
                edge_b: Edge::South,
                delta_edge: Some(Edge::SouthWest),
            },
            Container {
                edge_a: Edge::SouthEast,
                edge_b: Edge::North,
                delta_edge: Some(Edge::NorthEast),
            },
            Container {
                edge_a: Edge::SouthWest,
                edge_b: Edge::North,
                delta_edge: Some(Edge::NorthWest),
            },
            Container {
                edge_a: Edge::NorthEast,
                edge_b: Edge::South,
                delta_edge: Some(Edge::SouthEast),
            },
        ]
        .iter()
        .for_each(|container| {
            let idx_a = container.edge_a as usize;
            let idx_b = container.edge_b as usize;

            let val = arr[idx_a].min(arr[idx_b]);
            arr[idx_a] -= val;
            arr[idx_b] -= val;
            if let Some(edge) = container.delta_edge {
                arr[edge as usize] += val;
            }
        });
        let new_sum = arr.iter().sum::<usize>();
        if new_sum == sum {
            break;
        }
        sum = new_sum;
    }
    sum
}

fn parse(input: &str) -> Result<Vec<Edge>> {
    input.trim().split(',').map(Edge::with_str).collect()
}

fn part1(steps: &[Edge]) -> Result<usize> {
    Ok(distance(steps))
}

fn part2(steps: &[Edge]) -> Result<usize> {
    let mut max_steps = 0usize;
    for l in 1..=steps.len() {
        max_steps = max_steps.max(distance(&steps[0..l]));
    }
    Ok(max_steps)
}

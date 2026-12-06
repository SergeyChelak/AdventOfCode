use algo::Combinable;
use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 24: It Hangs in the Balance", parse, part1, part2)
}

fn parse(input: &str) -> Result<Vec<usize>> {
    input
        .lines()
        .map(|s| {
            s.parse::<usize>()
                .map_err(|_| format!("non numerical value found in input: `{s}`").into())
        })
        .collect()
}

// `combination_iter` exists for a vector only, so the weights are not taken as a slice
fn accommodate_boxes(weights: &Vec<usize>, trunks: usize) -> Option<usize> {
    let mut result: Option<usize> = None;
    let sum: usize = weights.iter().sum();
    if sum.is_multiple_of(trunks) {
        let target = sum / trunks;
        for k in 1..=weights.len() {
            result = weights
                .combination_iter(k)
                .filter(|arr| arr.iter().sum::<usize>() == target)
                .map(|arr| arr.iter().product())
                .min();
            if result.is_some() {
                break;
            }
        }
    }
    result
}

fn part1(weights: &Vec<usize>) -> Result<usize> {
    accommodate_boxes(weights, 3).ok_or("can't divide input weights with equal parts".into())
}

fn part2(weights: &Vec<usize>) -> Result<usize> {
    accommodate_boxes(weights, 4).ok_or("can't divide input weights with equal parts".into())
}

use algo::UnweightedGraph;
use launcher::{ExitCode, Result};

use std::collections::{HashMap, HashSet};

fn main() -> ExitCode {
    launcher::run("Day 7: The Sum of Its Parts", parse, part1, part2)
}

#[derive(Clone, Copy)]
struct Dependency {
    dependency: char,
    step: char,
}

fn parse(input: &str) -> Result<Vec<Dependency>> {
    input
        .lines()
        .map(|s| {
            let tokens = s.split(' ').collect::<Vec<&str>>();
            let step_at = |index: usize| {
                tokens
                    .get(index)
                    .and_then(|token| token.parse::<char>().ok())
                    .filter(char::is_ascii_uppercase)
                    .ok_or_else(|| format!("unknown instruction `{s}`"))
            };
            let dependency = step_at(1)?;
            let step = step_at(7)?;
            Ok(Dependency { dependency, step })
        })
        .collect()
}

fn part1(dependencies: &[Dependency]) -> Result<String> {
    let mut output: Vec<char> = Vec::new();
    let mut step_data = build_steps_data(dependencies);
    let steps = step_data.vertices().copied().collect::<Vec<_>>();
    loop {
        let finished = find_finished(&step_data, &output);
        if let Some(ch) = finished.first() {
            output.push(*ch);
            for step in &steps {
                step_data.remove_directed_edge(step, ch);
            }
        } else {
            break;
        }
    }
    Ok(output.iter().collect())
}

fn part2(dependencies: &[Dependency]) -> Result<usize> {
    distributed_duration(dependencies, 5, 60)
}

/// An edge leads from a step to a step it waits for.
type StepsData = UnweightedGraph<char>;

fn build_steps_data(input: &[Dependency]) -> StepsData {
    let mut steps = StepsData::new();
    for x in input {
        steps.add_directed_edge(x.step, x.dependency);
    }
    steps
}

fn find_finished(step_data: &StepsData, in_use: &[char]) -> Vec<char> {
    let mut finished = step_data
        .iter()
        .filter_map(|(x, set)| {
            if !in_use.contains(x) && set.is_empty() {
                Some(*x)
            } else {
                None
            }
        })
        .collect::<Vec<char>>();
    finished.sort();
    finished
}

fn distributed_duration(
    input: &[Dependency],
    workers: usize,
    minimal_step_duration: usize,
) -> Result<usize> {
    let mut step_data = build_steps_data(input);
    let steps = step_data.vertices().copied().collect::<Vec<_>>();
    let mut work_load = vec![0usize; workers];
    let mut deadline: HashMap<char, usize> = HashMap::new();
    let mut in_use: HashSet<char> = HashSet::new();
    loop {
        let mut next_step = |load: &[usize]| -> (usize, Vec<char>) {
            let mut active_load = load
                .iter()
                .copied()
                .filter(|x| *x > 0)
                .collect::<Vec<usize>>();
            if active_load.is_empty() {
                active_load.push(0);
            } else {
                active_load.sort();
            }
            for time in active_load.iter() {
                let mut finished = step_data
                    .iter()
                    .filter_map(|(x, set)| if set.is_empty() { Some(*x) } else { None })
                    .filter(|x| !in_use.contains(x))
                    .filter(|&x| {
                        let entry: &mut usize = deadline.entry(x).or_insert(0);
                        *entry <= *time
                    })
                    .collect::<Vec<char>>();
                if !finished.is_empty() {
                    finished.sort();
                    return (*time, finished);
                }
            }
            (usize::MAX, vec![])
        };
        let (time, finished) = next_step(&work_load);
        if finished.is_empty() {
            break;
        }
        for ch in finished {
            assert!(!in_use.contains(&ch), "Reusing char '{ch}'");
            // find less loaded worker
            let (idx, load) = work_load
                .iter()
                .map(|x| time.max(*x) + minimal_step_duration + 1 + (ch as u8 - b'A') as usize)
                .enumerate()
                .min_by(|(_, a), (_, b)| a.cmp(b))
                .expect("Failed to find less loaded worker");
            work_load[idx] = load;
            deadline.insert(ch, load);
            // shift deadline of the dependent steps
            for step in &steps {
                if step_data.remove_directed_edge(step, &ch) {
                    let entry: &mut usize = deadline.entry(*step).or_insert(load);
                    *entry = load.max(*entry);
                }
            }
            in_use.insert(ch);
        }
    }
    if in_use.len() != step_data.vertex_count() {
        return Err("some steps wait for each other".into());
    }
    Ok(*work_load.iter().max().unwrap())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example1() -> Result<()> {
        let dependencies = example_input()?;
        assert_eq!(part1(&dependencies)?, "CABDFE");
        Ok(())
    }

    #[test]
    fn example2() -> Result<()> {
        let dependencies = example_input()?;
        assert_eq!(distributed_duration(&dependencies, 2, 0)?, 15);
        Ok(())
    }

    fn example_input() -> Result<Vec<Dependency>> {
        let lines = [
            "Step C must be finished before step A can begin.",
            "Step C must be finished before step F can begin.",
            "Step A must be finished before step B can begin.",
            "Step A must be finished before step D can begin.",
            "Step B must be finished before step E can begin.",
            "Step D must be finished before step E can begin.",
            "Step F must be finished before step E can begin.",
        ];
        parse(&lines.join("\n"))
    }
}

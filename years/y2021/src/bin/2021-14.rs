use launcher::{ExitCode, Result};

use std::collections::HashMap;

fn main() -> ExitCode {
    launcher::run("Day 14: Extended Polymerization", parse, part1, part2)
}

type Chars = Vec<char>;
type Rules = HashMap<[char; 2], char>;

struct Instructions {
    template: Chars,
    rules: Rules,
}

fn parse(data: &str) -> Result<Instructions> {
    let (template, rules) = data
        .split_once("\n\n")
        .ok_or("no empty line between the template and the rules")?;
    let template = template.chars().collect::<Chars>();
    if template.is_empty() {
        return Err("the polymer template is empty".into());
    }
    let rules = rules
        .split('\n')
        .map(|x| x.trim())
        .filter(|x| !x.is_empty())
        .map(parse_rule)
        .collect::<Result<Rules>>()?;
    Ok(Instructions { template, rules })
}

fn parse_rule(data: &str) -> Result<([char; 2], char)> {
    let invalid = || format!("invalid rule format: `{data}`");
    let (inp, out) = data.split_once(" -> ").ok_or_else(invalid)?;
    if inp.len() != 2 || out.len() != 1 {
        return Err(invalid().into());
    }

    let mut iter = inp.chars();
    let in_1 = iter.next().ok_or_else(invalid)?;
    let in_2 = iter.next().ok_or_else(invalid)?;

    let out = out.chars().next().ok_or_else(invalid)?;
    Ok(([in_1, in_2], out))
}

fn calculate(instructions: &Instructions, times: usize) -> usize {
    let mut state = State::with(&instructions.template);
    for _ in 0..times {
        state.next(&instructions.rules);
    }
    state.delta()
}

fn part1(instructions: &Instructions) -> Result<usize> {
    Ok(calculate(instructions, 10))
}

fn part2(instructions: &Instructions) -> Result<usize> {
    Ok(calculate(instructions, 40))
}

struct State {
    frequencies: [usize; 256],
    pairs: HashMap<[char; 2], usize>,
}

impl State {
    fn with(template: &Chars) -> Self {
        let mut frequencies = [0usize; 256];
        template.iter().for_each(|ch| frequencies[ch_idx(*ch)] += 1);
        let mut pairs = HashMap::new();
        for w in template.windows(2) {
            *pairs.entry([w[0], w[1]]).or_insert(0) += 1;
        }
        Self { pairs, frequencies }
    }

    fn delta(&self) -> usize {
        let max_fr = self.frequencies.iter().max().unwrap();
        let min_fr = self
            .frequencies
            .iter()
            .filter(|val| **val > 0)
            .min()
            .unwrap();
        max_fr - min_fr
    }

    fn next(&mut self, rules: &Rules) {
        let mut next_pairs = HashMap::new();

        for (pair, count) in self.pairs.iter() {
            assert!(self.frequencies[ch_idx(pair[0])] > 0);
            assert!(self.frequencies[ch_idx(pair[1])] > 0);

            let Some(ch) = rules.get(pair) else {
                *next_pairs.entry(*pair).or_default() += count;
                continue;
            };
            *next_pairs.entry([pair[0], *ch]).or_default() += count;
            *next_pairs.entry([*ch, pair[1]]).or_default() += count;
            self.frequencies[ch_idx(*ch)] += count;
        }
        self.pairs = next_pairs;
    }
}

fn ch_idx(ch: char) -> usize {
    ch as u8 as usize
}

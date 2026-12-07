use algo::Counter;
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
    let rules = parsing::lines_with(rules, parse_rule)?;
    Ok(Instructions {
        template,
        rules: rules.into_iter().collect(),
    })
}

fn parse_rule(data: &str) -> Result<([char; 2], char)> {
    let (inp, out) = parsing::pair(data, " -> ")?;
    let mut iter = inp.chars();
    let (Some(in_1), Some(in_2), None) = (iter.next(), iter.next(), iter.next()) else {
        return Err("a rule is for a pair of elements".into());
    };
    Ok(([in_1, in_2], parsing::value(out)?))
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
    frequencies: Counter<char>,
    pairs: Counter<[char; 2]>,
}

impl State {
    fn with(template: &Chars) -> Self {
        let frequencies = template.iter().copied().collect();
        let pairs = template.windows(2).map(|w| [w[0], w[1]]).collect();
        Self { pairs, frequencies }
    }

    fn delta(&self) -> usize {
        let elements = self.frequencies.most_common();
        let (_, max_fr) = elements.first().unwrap();
        let (_, min_fr) = elements.last().unwrap();
        max_fr - min_fr
    }

    fn next(&mut self, rules: &Rules) {
        let mut next_pairs = Counter::new();

        for (pair, count) in self.pairs.iter() {
            assert!(self.frequencies.get(&pair[0]) > 0);
            assert!(self.frequencies.get(&pair[1]) > 0);

            let Some(ch) = rules.get(pair) else {
                next_pairs.add(*pair, count);
                continue;
            };
            next_pairs.add([pair[0], *ch], count);
            next_pairs.add([*ch, pair[1]], count);
            self.frequencies.add(*ch, count);
        }
        self.pairs = next_pairs;
    }
}

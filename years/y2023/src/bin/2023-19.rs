use algo::{PlainInterval, remove_first_and_last};
use launcher::{ExitCode, Result};

use std::{collections::HashMap, str::FromStr};

fn main() -> ExitCode {
    launcher::run("Day 19: Aplenty", parse, part1, part2)
}

type Int = u64;
type Part = [Int; 4];
type Interval = PlainInterval<Int>;
type Intervals = [Interval; 4];

const RATING_MIN: Int = 1;
const RATING_MAX: Int = 4000;
const WORKFLOW_START: &str = "in";
const WORKFLOW_ACCEPT: &str = "A";
const WORKFLOW_REJECT: &str = "R";

struct Workflow {
    id: String,
    rules: Vec<Rule>,
}

impl FromStr for Workflow {
    type Err = launcher::Error;

    fn from_str(value: &str) -> Result<Self> {
        let Some(index) = value.find('{') else {
            return Err(format!("bracket {{ is expected in workflow `{value}`").into());
        };
        let id = value[..index].to_string();
        let rules = remove_first_and_last(&value[index..])
            .split(',')
            .map(str::parse)
            .collect::<Result<Vec<_>>>()?;
        Ok(Self { id, rules })
    }
}

fn full_interval() -> Interval {
    Interval::new(RATING_MIN, RATING_MAX)
}

fn interval_len(interval: &Interval) -> Int {
    interval.end - interval.begin + 1
}

enum Criteria {
    Greater,
    Less,
}

enum Rule {
    Operation(Criteria, usize, Int, String),
    Jump(String),
}

impl Rule {
    fn exec(&self, part: &Part) -> Option<String> {
        match self {
            Rule::Jump(next) => Some(next.clone()),
            Rule::Operation(criteria, idx, value, next) => {
                let res = match criteria {
                    Criteria::Greater => part[*idx] > *value,
                    Criteria::Less => part[*idx] < *value,
                };
                if res { Some(next.clone()) } else { None }
            }
        }
    }

    fn interval(&self) -> Option<Interval> {
        match self {
            Rule::Jump(_) => None,
            Rule::Operation(Criteria::Greater, _, value, _) => {
                Some(Interval::new(value + 1, RATING_MAX))
            }
            Rule::Operation(Criteria::Less, _, value, _) => {
                Some(Interval::new(RATING_MIN, value - 1))
            }
        }
    }

    fn rev_interval(&self) -> Option<Interval> {
        match self {
            Rule::Jump(_) => None,
            Rule::Operation(Criteria::Greater, _, value, _) => {
                Some(Interval::new(RATING_MIN, *value))
            }
            Rule::Operation(Criteria::Less, _, value, _) => Some(Interval::new(*value, RATING_MAX)),
        }
    }
}

impl FromStr for Rule {
    type Err = launcher::Error;

    fn from_str(value: &str) -> Result<Self> {
        if let Some(idx) = value.find(':') {
            let unknown = || format!("unknown rule `{value}`");
            let chars = value.chars().collect::<Vec<_>>();
            let operand = ch_to_idx(chars[0])?;
            let number = value
                .get(2..idx)
                .ok_or_else(unknown)?
                .parse::<Int>()
                .map_err(|_| unknown())?;
            let jump = value[idx + 1..].to_string();
            let criteria = match chars[1] {
                '>' => Criteria::Greater,
                '<' => Criteria::Less,
                ch => return Err(format!("unexpected condition `{ch}`").into()),
            };
            Ok(Rule::Operation(criteria, operand, number, jump))
        } else {
            Ok(Self::Jump(value.to_string()))
        }
    }
}

struct System {
    parts: Vec<Part>,
    workflows: HashMap<String, Workflow>,
}

fn parse(input: &str) -> Result<System> {
    let (workflows, parts) = input
        .split_once("\n\n")
        .ok_or("no empty line between workflows and parts")?;

    let parts = parts
        .split_whitespace()
        .map(parse_ratings)
        .collect::<Result<Vec<_>>>()?;
    let workflows = workflows
        .split_whitespace()
        .map(|s| {
            let elem = s.parse::<Workflow>()?;
            Ok((elem.id.clone(), elem))
        })
        .collect::<Result<HashMap<_, _>>>()?;
    Ok(System { workflows, parts })
}

fn parse_ratings(value: &str) -> Result<Part> {
    let tokens = remove_first_and_last(value).split(',').collect::<Vec<_>>();
    let mut result = [0; 4];
    for token in tokens {
        let unknown = || format!("unknown rating `{token}`");
        let (tag_name, tag_str_value) = token.split_once('=').ok_or_else(unknown)?;
        let tag_value = tag_str_value.parse::<Int>().map_err(|_| unknown())?;
        let ch = tag_name.parse::<char>().map_err(|_| unknown())?;
        result[ch_to_idx(ch)?] = tag_value;
    }
    Ok(result)
}

fn part1(system: &System) -> Result<Int> {
    let mut accepted: Vec<&Part> = Vec::new();
    for part in &system.parts {
        let mut id = WORKFLOW_START.to_string();
        loop {
            let workflow = system
                .workflows
                .get(&id)
                .ok_or_else(|| format!("unknown workflow `{id}`"))?;
            for rule in &workflow.rules {
                if let Some(next) = rule.exec(part) {
                    id = next;
                    break;
                }
            }
            if id == WORKFLOW_ACCEPT {
                accepted.push(part);
                break;
            }
            if id == WORKFLOW_REJECT {
                break;
            }
        }
    }
    Ok(accepted.iter().map(|p| p.iter().sum::<Int>()).sum::<Int>())
}

fn part2(system: &System) -> Result<Int> {
    let mut accepted: Vec<Intervals> = Vec::new();
    let mut stack = vec![(WORKFLOW_START.to_string(), [full_interval(); 4])];
    while let Some(state) = stack.pop() {
        let id = state.0;
        let mut current = state.1;
        if id == WORKFLOW_ACCEPT {
            accepted.push(current);
            continue;
        }
        if id == WORKFLOW_REJECT {
            continue;
        }
        let Some(workflow) = system.workflows.get(&id) else {
            return Err(format!("unknown workflow `{id}`").into());
        };
        for rule in &workflow.rules {
            match rule {
                Rule::Jump(next) => stack.push((next.clone(), current)),
                Rule::Operation(_, idx, _, next) => {
                    let interval = rule.interval().unwrap();
                    if let Some(intersection) = interval.intersection(&current[*idx]) {
                        let mut tmp = current;
                        tmp[*idx] = intersection;
                        stack.push((next.clone(), tmp));
                    }
                    let interval = rule.rev_interval().unwrap();
                    if let Some(intersection) = interval.intersection(&current[*idx]) {
                        current[*idx] = intersection;
                    } else {
                        return Err("a rule leaves no ratings for the rules after it".into());
                    }
                }
            }
        }
    }
    Ok(accepted
        .iter()
        .map(|interval| interval.iter().map(interval_len).product::<Int>())
        .sum::<Int>())
}

fn ch_to_idx(ch: char) -> Result<usize> {
    match ch {
        'x' => Ok(0),
        'm' => Ok(1),
        'a' => Ok(2),
        's' => Ok(3),
        _ => Err(format!("unexpected tag id `{ch}`").into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex1() -> Result<()> {
        assert_eq!(part1(&example()?)?, 19114);
        Ok(())
    }

    #[test]
    fn ex2() -> Result<()> {
        assert_eq!(part2(&example()?)?, 167409079868000);
        Ok(())
    }

    fn example() -> Result<System> {
        let input = r#"
px{a<2006:qkq,m>2090:A,rfg}
pv{a>1716:R,A}
lnx{m>1548:A,A}
rfg{s<537:gd,x>2440:R,A}
qs{s>3448:A,lnx}
qkq{x<1416:A,crn}
crn{x>2662:A,R}
in{s<1351:px,qqz}
qqz{s>2770:qs,m<1801:hdj,R}
gd{a>3333:R,R}
hdj{m>838:A,pv}

{x=787,m=2655,a=1222,s=2876}
{x=1679,m=44,a=2067,s=496}
{x=2036,m=264,a=79,s=2244}
{x=2461,m=1339,a=466,s=291}
{x=2127,m=1623,a=2188,s=1013}
        "#;
        parse(input)
    }
}

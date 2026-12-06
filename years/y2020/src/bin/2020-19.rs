use algo::{Vec2, remove_first_and_last};
use launcher::{ExitCode, Result};

use std::collections::VecDeque;
use std::str::FromStr;

fn main() -> ExitCode {
    launcher::run("Day 19: Monster Messages", parse, part1, part2)
}

struct RawRule {
    index: usize,
    content: Rule,
}

#[derive(Clone)]
enum Rule {
    Value(char),
    Refer(Vec2<usize>),
}

fn calculate_valid_messages(rules: &[Rule], messages: &[String]) -> usize {
    messages
        .iter()
        .map(|s| s.chars().collect::<Vec<_>>())
        .filter(|m| is_match(m, rules))
        .count()
}

fn is_match(message: &[char], rules: &[Rule]) -> bool {
    let mut queue = VecDeque::new();

    queue.push_back((message, vec![0usize]));

    while let Some((msg, indices)) = queue.pop_front() {
        if msg.is_empty() && indices.is_empty() {
            return true;
        }

        if msg.is_empty() || indices.is_empty() || indices.len() > msg.len() {
            continue;
        }

        let indices_rest = &indices[1..];
        match &rules[indices[0]] {
            Rule::Value(ch) if *ch == msg[0] => {
                queue.push_back((&msg[1..], indices_rest.to_vec()));
            }
            Rule::Refer(subrules) => {
                for subrule in subrules {
                    let mut arr = subrule.clone();
                    arr.append(&mut indices_rest.to_vec());
                    queue.push_back((msg, arr));
                }
            }
            _ => continue,
        }
    }

    false
}

impl FromStr for RawRule {
    type Err = launcher::Error;

    fn from_str(value: &str) -> Result<Self> {
        let unknown = || format!("unknown rule `{value}`");
        let (index, data) = value.split_once(": ").ok_or_else(unknown)?;
        let index = index.parse::<usize>().map_err(|_| unknown())?;

        let content = if data.starts_with('"') {
            let val = remove_first_and_last(data);
            if val.len() != 1 {
                return Err(unknown().into());
            }
            let ch = val.chars().next().ok_or_else(unknown)?;
            Rule::Value(ch)
        } else {
            let conditions = data
                .split(" | ")
                .map(|s| {
                    s.split(' ')
                        .map(|x| x.parse::<usize>().map_err(|_| unknown()))
                        .collect::<std::result::Result<Vec<_>, _>>()
                })
                .collect::<std::result::Result<Vec<_>, _>>()?;

            Rule::Refer(conditions)
        };

        Ok(Self { index, content })
    }
}

struct Transmission {
    rules: Vec<Rule>,
    messages: Vec<String>,
}

fn parse(input: &str) -> Result<Transmission> {
    let (rules, messages) = input
        .split_once("\n\n")
        .ok_or("no empty line between rules and messages")?;
    let mut rules = rules
        .split('\n')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(str::parse)
        .collect::<Result<Vec<RawRule>>>()?;
    rules.sort_by_key(|elem| elem.index);
    if !rules.iter().enumerate().all(|(i, elem)| i == elem.index) {
        return Err("rule numbers must go from 0 without gaps".into());
    }
    let rules = rules
        .into_iter()
        .map(|elem| elem.content)
        .collect::<Vec<_>>();
    let refers_to_known = |rule: &Rule| match rule {
        Rule::Value(_) => true,
        Rule::Refer(subrules) => subrules.iter().flatten().all(|index| *index < rules.len()),
    };
    if !rules.iter().all(refers_to_known) {
        return Err("a rule refers to a rule that does not exist".into());
    }

    let messages = messages
        .split('\n')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .collect::<Vec<_>>();

    Ok(Transmission { rules, messages })
}

fn part1(transmission: &Transmission) -> Result<usize> {
    Ok(calculate_valid_messages(
        &transmission.rules,
        &transmission.messages,
    ))
}

fn part2(transmission: &Transmission) -> Result<usize> {
    let mut rules = transmission.rules.clone();
    if rules.len() <= 42 {
        return Err("the rules 8, 11, 31 and 42 are expected".into());
    }
    rules[8] = "8: 42 | 42 8".parse::<RawRule>()?.content;
    rules[11] = "11: 42 31 | 42 11 31".parse::<RawRule>()?.content;
    Ok(calculate_valid_messages(&rules, &transmission.messages))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_val() -> Result<()> {
        let rule = r#"2: "a""#.parse::<RawRule>()?;
        assert_eq!(rule.index, 2);
        assert!(matches!(rule.content, Rule::Value('a')));
        Ok(())
    }

    #[test]
    fn parse_cond_1() -> Result<()> {
        let rule = "61: 19 2".parse::<RawRule>()?;
        assert_eq!(rule.index, 61);
        let arr = vec![vec![19, 2]];
        match rule.content {
            Rule::Refer(r) => assert_eq!(r, arr),
            _ => panic!("Parse error"),
        }
        Ok(())
    }

    #[test]
    fn parse_cond_2() -> Result<()> {
        let rule = "18: 38 2 | 108 118".parse::<RawRule>()?;
        assert_eq!(rule.index, 18);
        let arr = vec![vec![38, 2], vec![108, 118]];
        match rule.content {
            Rule::Refer(r) => assert_eq!(r, arr),
            _ => panic!("Parse error"),
        }
        Ok(())
    }

    #[test]
    fn case_1() -> Result<()> {
        let input = r#"0: 4 1 5
        1: 2 3 | 3 2
        2: 4 4 | 5 5
        3: 4 5 | 5 4
        4: "a"
        5: "b"

        ababbb
        bababa
        abbbab
        aaabbb
        aaaabbb"#;
        let transmission = parse(input)?;
        assert_eq!(part1(&transmission)?, 2);
        Ok(())
    }
}

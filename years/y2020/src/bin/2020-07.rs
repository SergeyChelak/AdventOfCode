use launcher::{ExitCode, Result};

use std::collections::{HashMap, HashSet, VecDeque};
use std::str::FromStr;

fn main() -> ExitCode {
    launcher::run("Day 7: Handy Haversacks", parse, part1, part2)
}

type Color = String;

#[derive(Debug, PartialEq, Eq)]
struct Content {
    color: Color,
    count: usize,
}

impl FromStr for Content {
    type Err = launcher::Error;

    fn from_str(value: &str) -> Result<Self> {
        let unknown = || format!("unknown content `{value}`");
        let tokens = value.split(" ").collect::<Vec<_>>();
        if tokens.len() < 3 {
            return Err(unknown().into());
        }

        let count = tokens[0].parse::<usize>().map_err(|_| unknown())?;

        let color = [tokens[1], tokens[2]].join(" ");

        Ok(Self { color, count })
    }
}

struct Entry {
    color: Color,
    contains: Vec<Content>,
}

impl FromStr for Entry {
    type Err = launcher::Error;

    fn from_str(value: &str) -> Result<Self> {
        let (color, contain) = value
            .split_once(" bags contain ")
            .ok_or_else(|| format!("unknown rule `{value}`"))?;

        let color = color.to_string();

        if contain.starts_with("no other") {
            return Ok(Self {
                color,
                contains: Vec::new(),
            });
        }
        let contains = contain.split(", ").map(str::parse).collect::<Result<_>>()?;
        Ok(Self { color, contains })
    }
}

const SHINY_GOLD: &str = "shiny gold";

fn parse(input: &str) -> Result<HashMap<Color, Vec<Content>>> {
    input
        .lines()
        .map(str::parse::<Entry>)
        .map(|e| e.map(|e| (e.color, e.contains)))
        .collect()
}

fn part1(bags: &HashMap<Color, Vec<Content>>) -> Result<usize> {
    let mut colors = VecDeque::new();
    colors.push_back(SHINY_GOLD);
    let mut seen = HashSet::<&str>::new();
    let mut count = 0;
    while let Some(color) = colors.pop_front() {
        for (k, v) in bags.iter() {
            if seen.contains(k.as_str()) {
                continue;
            }
            let hit = v.iter().map(|x| x.color.as_str()).any(|x| x == color);
            if hit {
                seen.insert(k);
                count += 1;
                colors.push_back(k);
            }
        }
    }
    Ok(count)
}

fn part2(bags: &HashMap<Color, Vec<Content>>) -> Result<usize> {
    // shiny gold also included, that's why subtract 1
    Ok(nested_count(bags, SHINY_GOLD) - 1)
}

fn nested_count(bags: &HashMap<Color, Vec<Content>>, current: &str) -> usize {
    let Some(content) = bags.get(current) else {
        // unreachable
        return 1;
    };

    let mut count = 1;
    for elem in content {
        let k = elem.count * nested_count(bags, elem.color.as_str());
        count += k;
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entry_parse() -> Result<()> {
        {
            let e: Entry =
                "light red bags contain 1 bright white bag, 2 muted yellow bags.".parse()?;
            assert_eq!(e.color, "light red");
            assert_eq!(
                e.contains,
                vec![
                    Content {
                        color: "bright white".to_string(),
                        count: 1
                    },
                    Content {
                        color: "muted yellow".to_string(),
                        count: 2
                    },
                ]
            )
        }

        {
            let e: Entry = "faded blue bags contain no other bags.".parse()?;
            assert_eq!(e.color, "faded blue");
            assert!(e.contains.is_empty())
        }

        {
            let e: Entry = "bright white bags contain 1 shiny gold bag.".parse()?;
            assert_eq!(e.color, "bright white");
            assert_eq!(
                e.contains,
                vec![Content {
                    color: "shiny gold".to_string(),
                    count: 1
                },]
            )
        }
        Ok(())
    }

    #[test]
    fn case_1() -> Result<()> {
        assert_eq!(part1(&example()?)?, 4);
        Ok(())
    }

    #[test]
    fn case_2() -> Result<()> {
        assert_eq!(part2(&example()?)?, 32);
        Ok(())
    }

    fn example() -> Result<HashMap<Color, Vec<Content>>> {
        let lines = [
            "light red bags contain 1 bright white bag, 2 muted yellow bags.",
            "dark orange bags contain 3 bright white bags, 4 muted yellow bags.",
            "bright white bags contain 1 shiny gold bag.",
            "muted yellow bags contain 2 shiny gold bags, 9 faded blue bags.",
            "shiny gold bags contain 1 dark olive bag, 2 vibrant plum bags.",
            "dark olive bags contain 3 faded blue bags, 4 dotted black bags.",
            "vibrant plum bags contain 5 faded blue bags, 6 dotted black bags.",
            "faded blue bags contain no other bags.",
            "dotted black bags contain no other bags.",
        ];
        parse(&lines.join("\n"))
    }

    #[test]
    fn case_2_1() -> Result<()> {
        let lines = [
            "shiny gold bags contain 2 dark red bags.",
            "dark red bags contain 2 dark orange bags.",
            "dark orange bags contain 2 dark yellow bags.",
            "dark yellow bags contain 2 dark green bags.",
            "dark green bags contain 2 dark blue bags.",
            "dark blue bags contain 2 dark violet bags.",
            "dark violet bags contain no other bags.",
        ];
        let bags = parse(&lines.join("\n"))?;
        assert_eq!(part2(&bags)?, 126);
        Ok(())
    }
}

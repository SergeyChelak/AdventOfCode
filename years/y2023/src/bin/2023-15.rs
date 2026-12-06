use launcher::{ExitCode, Result};

use std::str::FromStr;

fn main() -> ExitCode {
    launcher::run("Day 15: Lens Library", parse, part1, part2)
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Lens {
    name: String,
    focal_len: u32,
}

enum Step {
    FocalLength(String, u32),
    Remove(String),
}

impl Step {
    fn name(&self) -> &str {
        match self {
            Self::FocalLength(name, _) | Self::Remove(name) => name.as_str(),
        }
    }
}

impl FromStr for Step {
    type Err = launcher::Error;

    fn from_str(value: &str) -> Result<Self> {
        let unknown = || format!("unknown step `{value}`");
        if let Some((name, foc)) = value.split_once('=') {
            let length = foc.parse::<u32>().map_err(|_| unknown())?;
            Ok(Self::FocalLength(name.to_string(), length))
        } else {
            let name = value.strip_suffix('-').ok_or_else(unknown)?;
            Ok(Self::Remove(name.to_string()))
        }
    }
}

fn hash(s: &str) -> u32 {
    s.chars().fold(0u32, |acc, ch| {
        let cur = ch as u8 as u32;
        (acc + cur) * 17 % 256
    })
}

fn focusing_power(boxes: &[Vec<Lens>]) -> usize {
    boxes
        .iter()
        .enumerate()
        .map(|(box_idx, b)| {
            b.iter()
                .enumerate()
                .map(|(idx, elem)| (box_idx + 1) * (idx + 1) * elem.focal_len as usize)
                .sum::<usize>()
        })
        .sum()
}

fn parse(input: &str) -> Result<Vec<String>> {
    let steps = input
        .trim()
        .split(',')
        .map(|x| x.to_string())
        .collect::<Vec<_>>();
    Ok(steps)
}

fn part1(steps: &[String]) -> Result<u32> {
    Ok(steps.iter().map(|s| hash(s)).sum::<u32>())
}

fn part2(steps: &[String]) -> Result<usize> {
    let steps = steps
        .iter()
        .map(|val| val.parse::<Step>())
        .collect::<Result<Vec<_>>>()?;
    let mut boxes = vec![Vec::<Lens>::new(); 256];
    for step in steps {
        let name = step.name();
        let id = hash(name) as usize;
        let b = &mut boxes[id];
        let position = b.iter().position(|elem| elem.name == name);
        match step {
            Step::FocalLength(_, len) => {
                if let Some(idx) = position {
                    b[idx].focal_len = len;
                } else {
                    b.push(Lens {
                        name: name.to_string(),
                        focal_len: len,
                    })
                }
            }
            Step::Remove(_) => {
                if let Some(idx) = position {
                    b.remove(idx);
                }
            }
        }
    }
    Ok(focusing_power(&boxes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_examples() {
        assert_eq!(hash("HASH"), 52);
        assert_eq!(hash("rn=1"), 30);
    }

    #[test]
    fn ex1() -> Result<()> {
        assert_eq!(part1(&example()?)?, 1320);
        Ok(())
    }

    #[test]
    fn ex2() -> Result<()> {
        assert_eq!(part2(&example()?)?, 145);
        Ok(())
    }

    fn example() -> Result<Vec<String>> {
        parse("rn=1,cm-,qp=3,cm=2,qp-,pc=4,ot=9,ab=5,pc-,pc=6,ot=7")
    }
}

use launcher::{ExitCode, Result};

use std::str::FromStr;

fn main() -> ExitCode {
    launcher::run("Day 16: Permutation Promenade", parse, part1, part2)
}

enum Movement {
    Spin(usize),
    Exchange(usize, usize),
    Partner(char, char),
}

impl FromStr for Movement {
    type Err = launcher::Error;

    fn from_str(value: &str) -> Result<Self> {
        let (kind, params) = value.split_at_checked(1).ok_or("unknown movement")?;
        match kind {
            "s" => Ok(Self::Spin(parsing::value(params)?)),
            "x" => Self::parse_exchange(params),
            "p" => Self::parse_partner(params),
            _ => Err("unknown movement".into()),
        }
    }
}

impl Movement {
    fn parse_exchange(s: &str) -> Result<Self> {
        let (a, b) = parsing::pair(s, '/')?;
        let (a, b) = (parsing::value(a)?, parsing::value(b)?);
        // positions of the 16 programs
        if a >= 16 || b >= 16 {
            return Err("there are only 16 positions to exchange".into());
        }
        Ok(Self::Exchange(a, b))
    }

    fn parse_partner(s: &str) -> Result<Self> {
        let (a, b) = parsing::pair(s, '/')?;
        Ok(Self::Partner(parsing::value(a)?, parsing::value(b)?))
    }
}

type CharArray = Vec<char>;

fn parse(input: &str) -> Result<Vec<Movement>> {
    Ok(parsing::list(input, ',')?)
}

fn perform(movements: &[Movement], times: usize) -> String {
    let mut arr = CharArray::with_capacity(16);
    ('a'..='p').for_each(|ch| arr.push(ch));
    let mut permutations: Vec<String> = Vec::new();
    permutations.push(arr.iter().collect());
    loop {
        for movement in movements {
            match movement {
                Movement::Spin(count) => {
                    let shift = *count % arr.len();
                    arr.rotate_right(shift)
                }
                Movement::Exchange(a, b) => arr.swap(*a, *b),
                Movement::Partner(a, b) => arr.iter_mut().for_each(|ch| {
                    if *ch == *a {
                        *ch = *b;
                    } else if *ch == *b {
                        *ch = *a;
                    }
                }),
            }
        }
        let tmp = arr.iter().collect();
        if permutations.contains(&tmp) {
            break;
        }
        permutations.push(tmp);
    }
    let period = permutations.len();
    permutations[times % period].clone()
}

fn part1(movements: &[Movement]) -> Result<String> {
    Ok(perform(movements, 1))
}

fn part2(movements: &[Movement]) -> Result<String> {
    Ok(perform(movements, 1000000000))
}

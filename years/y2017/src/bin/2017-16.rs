use algo::ArraySpin;
use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 16: Permutation Promenade", parse, part1, part2)
}

enum Movement {
    Spin(usize),
    Exchange(usize, usize),
    Partner(char, char),
}

impl Movement {
    fn from_str(value: &str) -> Result<Self> {
        let unknown = || format!("unknown movement `{value}`");
        let (kind, params) = value.split_at_checked(1).ok_or_else(unknown)?;
        match kind {
            "s" => Self::parse_spin(params),
            "x" => Self::parse_exchange(params),
            "p" => Self::parse_partner(params),
            _ => Err(unknown().into()),
        }
    }

    fn parse_spin(s: &str) -> Result<Self> {
        let num = s
            .parse::<usize>()
            .map_err(|_| format!("unknown spin `{s}`"))?;
        Ok(Self::Spin(num))
    }

    fn parse_exchange(s: &str) -> Result<Self> {
        let unknown = || format!("unknown exchange `{s}`");
        let (a, b) = s.split_once('/').ok_or_else(unknown)?;
        let a = a.parse::<usize>().map_err(|_| unknown())?;
        let b = b.parse::<usize>().map_err(|_| unknown())?;
        // positions of the 16 programs
        if a >= 16 || b >= 16 {
            return Err(unknown().into());
        }
        Ok(Self::Exchange(a, b))
    }

    fn parse_partner(s: &str) -> Result<Self> {
        let unknown = || format!("unknown partner `{s}`");
        let (a, b) = s.split_once('/').ok_or_else(unknown)?;
        let a = a.parse::<char>().map_err(|_| unknown())?;
        let b = b.parse::<char>().map_err(|_| unknown())?;
        Ok(Self::Partner(a, b))
    }
}

type CharArray = Vec<char>;

fn parse(input: &str) -> Result<Vec<Movement>> {
    input.trim().split(',').map(Movement::from_str).collect()
}

fn perform(movements: &[Movement], times: usize) -> String {
    let mut arr = CharArray::with_capacity(16);
    ('a'..='p').for_each(|ch| arr.push(ch));
    let mut permutations: Vec<String> = Vec::new();
    permutations.push(arr.iter().collect());
    loop {
        for movement in movements {
            match movement {
                Movement::Spin(count) => arr.spin_right(*count),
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

use launcher::{ExitCode, NoAnswer, Result};

fn main() -> ExitCode {
    launcher::run("Day 25: Code Chronicle", parse, part1, part2)
}

type Pins = [u8; 5];
type Heights = Vec<Pins>;

struct Schematics {
    locks: Heights,
    keys: Heights,
}

fn parse(input: &str) -> Result<Schematics> {
    let tokens = input
        .split("\n\n")
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>();
    let mut locks = Heights::new();
    let mut keys = Heights::new();
    for token in tokens {
        let (id, pins) = parse_pins(token)?;
        if id == '#' {
            locks.push(pins);
        } else {
            keys.push(pins);
        }
    }
    Ok(Schematics { locks, keys })
}

fn parse_pins(s: &str) -> Result<(char, Pins)> {
    let id = s.chars().next().ok_or("invalid pin block")?;
    let lines = s.split('\n').collect::<Vec<_>>();
    let mut pins = [0; 5];
    for line in lines.iter().skip(1) {
        for (i, ch) in line.chars().enumerate() {
            if ch != id {
                continue;
            }
            let pin = pins
                .get_mut(i)
                .ok_or("a pin block is wider than five columns")?;
            *pin += 1;
            if *pin >= 6 {
                return Err("a pin block has a column longer than five".into());
            }
        }
    }
    if id == '.' {
        pins.iter_mut().for_each(|x| *x = 5 - *x);
    }
    Ok((id, pins))
}

fn part1(schematics: &Schematics) -> Result<usize> {
    let mut total = 0;
    for lock in &schematics.locks {
        for key in &schematics.keys {
            if is_fit(lock, key) {
                total += 1;
            }
        }
    }
    Ok(total)
}

/// The last day of the year has one part.
fn part2(_: &Schematics) -> Result<NoAnswer> {
    Ok(NoAnswer)
}

fn is_fit(lock: &Pins, keys: &Pins) -> bool {
    lock.iter().zip(keys.iter()).all(|(x, y)| *x + *y < 6)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_lock() -> Result<()> {
        let (id, pins) = parse_pins(
            "#####
.####
.####
.####
.#.#.
.#...
.....",
        )?;
        assert_eq!(id, '#');
        assert_eq!(pins, [0, 5, 3, 4, 3]);
        Ok(())
    }

    #[test]
    fn parse_key() -> Result<()> {
        let (id, pins) = parse_pins(
            ".....
#....
#....
#...#
#.#.#
#.###
#####",
        )?;
        assert_eq!(id, '.');
        assert_eq!(pins, [5, 0, 2, 1, 3]);
        Ok(())
    }

    #[test]
    fn fit() {
        assert!(!is_fit(&[0, 5, 3, 4, 3], &[5, 0, 2, 1, 3]));
        assert!(!is_fit(&[0, 5, 3, 4, 3], &[4, 3, 4, 0, 2]));
        assert!(is_fit(&[0, 5, 3, 4, 3], &[3, 0, 2, 0, 1]));
        assert!(!is_fit(&[1, 2, 0, 5, 3], &[5, 0, 2, 1, 3]));
        assert!(is_fit(&[1, 2, 0, 5, 3], &[4, 3, 4, 0, 2]));
        assert!(is_fit(&[1, 2, 0, 5, 3], &[3, 0, 2, 0, 1]));
    }
}

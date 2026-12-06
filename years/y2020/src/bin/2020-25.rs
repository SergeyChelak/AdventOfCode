use launcher::{ExitCode, NoAnswer, Result};

fn main() -> ExitCode {
    launcher::run("Day 25: Combo Breaker", parse, part1, part2)
}

type Int = usize;

struct PublicKeys {
    pk1: Int,
    pk2: Int,
}

fn parse(input: &str) -> Result<PublicKeys> {
    let lines = input.lines().collect::<Vec<_>>();
    let [pk1, pk2] = lines.as_slice() else {
        return Err("two lines are expected: the public keys".into());
    };
    let public_key = |s: &str| -> Result<Int> {
        match s.parse::<Int>() {
            Ok(pk) if (1..MODULUS).contains(&pk) => Ok(pk),
            _ => Err(format!("invalid public key `{s}`").into()),
        }
    };

    Ok(PublicKeys {
        pk1: public_key(pk1)?,
        pk2: public_key(pk2)?,
    })
}

fn part1(keys: &PublicKeys) -> Result<Int> {
    let loops = calc_loops(7, keys.pk1).ok_or("no loop size gives the public key")?;
    let key = transform(keys.pk2, loops);
    Ok(key)
}

/// The last day of the year has one part.
fn part2(_: &PublicKeys) -> Result<NoAnswer> {
    Ok(NoAnswer)
}

const MODULUS: Int = 20201227;

fn transform(subject: Int, loops: Int) -> Int {
    let mut val = 1;
    for _ in 0..loops {
        val *= subject;
        val %= MODULUS;
    }
    val
}

fn calc_loops(subject: Int, pk: Int) -> Option<Int> {
    let mut val = 1;
    for i in 1.. {
        val *= subject;
        val %= MODULUS;
        if val == pk {
            return Some(i);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case1() -> Result<()> {
        let keys = PublicKeys {
            pk1: 5764801,
            pk2: 17807724,
        };
        assert_eq!(part1(&keys)?, 14897079);
        Ok(())
    }

    #[test]
    fn loops_count() {
        {
            let pk = 5764801;
            let count = calc_loops(7, pk);
            assert_eq!(Some(8), count);
        }

        {
            let pk = 17807724;
            let count = calc_loops(7, pk);
            assert_eq!(Some(11), count);
        }
    }
}

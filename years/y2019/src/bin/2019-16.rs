use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 16: Flawed Frequency Transmission", parse, part1, part2)
}

type Int = i64;

fn parse(input: &str) -> Result<Vec<Int>> {
    input
        .trim()
        .chars()
        .map(|x| {
            x.to_digit(10)
                .map(|x| x as Int)
                .ok_or_else(|| format!("`{x}` is not a digit").into())
        })
        .collect()
}

fn first_digits(signal: &[Int], phases: usize) -> String {
    process(signal, phases)
        .iter()
        .take(8)
        .map(|x| x.to_string())
        .collect::<String>()
}

fn part1(signal: &[Int]) -> Result<String> {
    Ok(first_digits(signal, 100))
}

fn part2(signal: &[Int]) -> Result<String> {
    let offset = signal
        .iter()
        .take(7)
        .fold(0usize, |acc, x| acc * 10 + *x as usize);

    let mut input = (0..10_000)
        .flat_map(|_| signal.to_vec())
        .collect::<Vec<Int>>();
    if offset <= input.len() / 2 {
        return Err("solution is not applicable".into());
    }
    let input = input
        .get_mut(offset..)
        .ok_or("the offset of the message is beyond the signal")?;
    for _ in 0..100 {
        let mut total = 0;
        input.iter_mut().rev().for_each(|x| {
            total += *x;
            *x = total % 10;
        });
    }

    let message = input
        .iter()
        .take(8)
        .map(|x| x.to_string())
        .collect::<String>();
    Ok(message)
}

fn process(input: &[Int], phases: usize) -> Vec<Int> {
    let mut data = input.to_owned();
    for _ in 0..phases {
        data = process_phase(&data);
    }
    data
}

fn process_phase(input: &[Int]) -> Vec<Int> {
    (0..input.len())
        .map(|step| process_step(input, step))
        .collect::<Vec<_>>()
}

fn process_step(input: &[Int], step: usize) -> Int {
    input
        .iter()
        .enumerate()
        .map(|(i, val)| *val * pattern(step + 1, i + 1))
        .sum::<Int>()
        .abs()
        % 10
}

fn pattern(step: usize, at: usize) -> Int {
    assert!(step > 0);
    let base_pattern = [0, 1, 0, -1];
    let period = base_pattern.len() * step;
    let mut position = at % period;
    position /= step;
    assert!(
        position < base_pattern.len(),
        "f({step},{at}) :: position {position}, len {}, period {period}",
        base_pattern.len()
    );
    base_pattern[position]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pattern_test() {
        {
            let output = (0..8).map(|x| pattern(1, x)).collect::<Vec<_>>();
            assert_eq!(output, [0, 1, 0, -1, 0, 1, 0, -1]);
        }
        {
            let output = (0..8).map(|x| pattern(2, x)).collect::<Vec<_>>();
            assert_eq!(output, [0, 0, 1, 1, 0, 0, -1, -1]);
        }
        {
            let output = (0..12).map(|x| pattern(3, x)).collect::<Vec<_>>();
            assert_eq!(output, [0, 0, 0, 1, 1, 1, 0, 0, 0, -1, -1, -1]);
        }
        {
            let output = (0..24).map(|x| pattern(3, x)).collect::<Vec<_>>();
            assert_eq!(
                output,
                [
                    0, 0, 0, 1, 1, 1, 0, 0, 0, -1, -1, -1, 0, 0, 0, 1, 1, 1, 0, 0, 0, -1, -1, -1
                ]
            );
        }
    }

    #[test]
    fn case_1() -> Result<()> {
        let signal = parse("12345678")?;
        assert_eq!("01029498", first_digits(&signal, 4));
        Ok(())
    }

    #[test]
    fn case_2() -> Result<()> {
        let signal = parse("80871224585914546619083218645595")?;
        assert_eq!(part1(&signal)?, "24176176");
        Ok(())
    }

    #[test]
    fn case_3() -> Result<()> {
        let signal = parse("19617804207202209144916044189917")?;
        assert_eq!(part1(&signal)?, "73745418");
        Ok(())
    }

    #[test]
    fn case_pt2_1() -> Result<()> {
        let signal = parse("03036732577212944063491565474664")?;
        assert_eq!(part2(&signal)?, "84462026");
        Ok(())
    }

    #[test]
    fn case_pt2_2() -> Result<()> {
        let signal = parse("02935109699940807407585447034323")?;
        assert_eq!(part2(&signal)?, "78725270");
        Ok(())
    }

    #[test]
    fn case_pt2_3() -> Result<()> {
        let signal = parse("03081770884921959731165446850517")?;
        assert_eq!(part2(&signal)?, "53553731");
        Ok(())
    }
}

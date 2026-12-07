use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 15: Dueling Generators", parse, part1, part2)
}

type Value = u64;

struct Generator {
    value: Value,
    factor: Value,
    filter: Value,
}

impl Generator {
    fn gen_a(value: Value) -> Self {
        Self {
            value,
            factor: 16807,
            filter: 4,
        }
    }

    fn gen_b(value: Value) -> Self {
        Self {
            value,
            factor: 48271,
            filter: 8,
        }
    }

    fn next(&mut self) {
        self.value = self.value * self.factor % 2147483647;
    }

    fn next_filtered(&mut self) {
        loop {
            self.next();
            if self.value.is_multiple_of(self.filter) {
                break;
            }
        }
    }
}

struct StartValues {
    start_a: Value,
    start_b: Value,
}

fn parse(input: &str) -> Result<StartValues> {
    // a start value of 32 bits cannot overflow the first multiplication
    let [start_a, start_b]: [u32; 2] = parsing::exact_numbers(input)?;
    Ok(StartValues {
        start_a: Value::from(start_a),
        start_b: Value::from(start_b),
    })
}

fn count_matches(values: &StartValues, max_pairs: usize, next: &impl Fn(&mut Generator)) -> i32 {
    let mut gen_a = Generator::gen_a(values.start_a);
    let mut gen_b = Generator::gen_b(values.start_b);
    let mut count = 0;
    for _ in 0..max_pairs {
        let val_a = gen_a.value & 0xffff;
        let val_b = gen_b.value & 0xffff;
        if val_a == val_b {
            count += 1;
        }
        next(&mut gen_a);
        next(&mut gen_b);
    }
    count
}

fn part1(values: &StartValues) -> Result<i32> {
    Ok(count_matches(
        values,
        40_000_000,
        &|generator: &mut Generator| generator.next(),
    ))
}

fn part2(values: &StartValues) -> Result<i32> {
    Ok(count_matches(
        values,
        5_000_000,
        &|generator: &mut Generator| generator.next_filtered(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example1() -> Result<()> {
        let values = StartValues {
            start_a: 65,
            start_b: 8921,
        };
        assert_eq!(part1(&values)?, 588);
        Ok(())
    }
}

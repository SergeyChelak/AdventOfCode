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
    let lines = input.lines().collect::<Vec<_>>();
    let [line_a, line_b] = lines.as_slice() else {
        return Err("start values of generators A and B are expected".into());
    };
    Ok(StartValues {
        start_a: start_value(line_a, "Generator A starts with ")?,
        start_b: start_value(line_b, "Generator B starts with ")?,
    })
}

fn start_value(line: &str, prefix: &str) -> Result<Value> {
    let unknown = || format!("unknown generator `{line}`");
    let value = line.strip_prefix(prefix).ok_or_else(unknown)?;
    // a start value of 32 bits cannot overflow the first multiplication
    let value = value.parse::<u32>().map_err(|_| unknown())?;
    Ok(Value::from(value))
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

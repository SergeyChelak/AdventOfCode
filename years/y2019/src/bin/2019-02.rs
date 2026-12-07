use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 2: 1202 Program Alarm", parse, part1, part2)
}

type Int = usize;

fn parse(input: &str) -> Result<Vec<Int>> {
    let program = input
        .trim()
        .split(',')
        .map(|s| {
            s.parse::<Int>()
                .map_err(|_| format!("unknown value `{s}`").into())
        })
        .collect::<Result<Vec<_>>>()?;
    if program.len() < 3 {
        return Err("the program has no place for a noun and a verb".into());
    }
    Ok(program)
}

fn part1(program: &[Int]) -> Result<Int> {
    let mut data = program.to_vec();
    data[1] = 12;
    data[2] = 2;
    execute(&mut data)?;
    Ok(data[0])
}

fn part2(program: &[Int]) -> Result<usize> {
    let target = 19690720;
    for noun in 0usize..=99 {
        for verb in 0usize..=99 {
            let mut data = program.to_vec();
            data[1] = noun;
            data[2] = verb;
            execute(&mut data)?;
            if data[0] == target {
                let result = 100 * noun + verb;
                return Ok(result);
            }
        }
    }
    Err("no noun and verb produce the target output".into())
}

fn execute(data: &mut [Int]) -> Result<()> {
    let outside = |address: Int| format!("address {address} is outside of the program");
    let size = data.len();
    let mut index = 0usize;
    while index + 4 < size {
        let slice = &data[index..index + 4];
        let opcode = slice[0];
        let first_at = slice[1];
        let first = *data.get(first_at).ok_or_else(|| outside(first_at))?;
        let second_at = slice[2];
        let second = *data.get(second_at).ok_or_else(|| outside(second_at))?;
        let result_at = slice[3];
        *data.get_mut(result_at).ok_or_else(|| outside(result_at))? = match opcode {
            1 => first + second,
            2 => first * second,
            99 => break,
            x => return Err(format!("unexpected opcode {x}").into()),
        };
        index += 4;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_1() -> Result<()> {
        let mut data = parse("1,9,10,3,2,3,11,0,99,30,40,50")?;
        execute(&mut data)?;
        assert_eq!(data[0], 3500);
        Ok(())
    }
}

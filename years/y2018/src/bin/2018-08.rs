use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 8: Memory Maneuver", parse, part1, part2)
}

type Int = usize;

fn parse(input: &str) -> Result<Vec<Int>> {
    input
        .split_whitespace()
        .map(|x| {
            x.parse::<Int>()
                .map_err(|_| format!("non int value `{x}` in the input").into())
        })
        .collect()
}

fn part1(numbers: &[Int]) -> Result<Int> {
    let mut sum = 0;
    sum_metadata(numbers, &mut 0, &mut sum);
    Ok(sum)
}

fn part2(numbers: &[Int]) -> Result<usize> {
    Ok(calc_root_node(numbers, &mut 0))
}

fn sum_metadata(input: &[Int], pos: &mut usize, sum: &mut Int) {
    let child_count = input[*pos];
    let metadata_count = input[*pos + 1];
    *pos += 2;
    (0..child_count).for_each(|_| sum_metadata(input, pos, sum));
    (0..metadata_count).for_each(|_| {
        *sum += input[*pos];
        *pos += 1;
    });
}

fn calc_root_node(input: &[Int], pos: &mut usize) -> usize {
    let child_count = input[*pos];
    let metadata_count = input[*pos + 1];
    *pos += 2;
    let mut children: Vec<Int> = Vec::with_capacity(child_count);
    for _ in 0..child_count {
        let val = calc_root_node(input, pos);
        children.push(val);
    }
    let metadata = &input[*pos..*pos + metadata_count];
    *pos += metadata_count;
    if child_count == 0 {
        metadata.iter().sum::<usize>()
    } else {
        metadata
            .iter()
            .filter_map(|&x| {
                if x > 0 && x <= child_count {
                    Some(x)
                } else {
                    None
                }
            })
            .map(|x| children[x - 1])
            .sum::<usize>()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example1() -> Result<()> {
        let input = input_data()?;
        let mut sum = 0;
        sum_metadata(&input, &mut 0, &mut sum);
        assert_eq!(sum, 138);
        Ok(())
    }

    #[test]
    fn example2() -> Result<()> {
        let input = input_data()?;
        let val = calc_root_node(&input, &mut 0);
        assert_eq!(val, 66);
        Ok(())
    }

    fn input_data() -> Result<Vec<Int>> {
        parse("2 3 0 3 10 11 12 1 1 0 1 99 2 1 1 2")
    }
}

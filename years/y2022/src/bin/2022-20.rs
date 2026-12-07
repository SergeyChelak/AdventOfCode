use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 20: Grove Positioning System", parse, part1, part2)
}

type Int = isize;

fn parse(data: &str) -> Result<Vec<Int>> {
    let numbers = data
        .lines()
        .map(|l| {
            l.parse::<Int>()
                .map_err(|_| format!("unknown number `{l}`"))
        })
        .collect::<std::result::Result<Vec<_>, _>>()?;
    // a single number has no other position to move to
    if numbers.len() < 2 {
        return Err("at least two numbers are expected".into());
    }
    Ok(numbers)
}

fn part1(numbers: &[Int]) -> Result<Int> {
    let mixed = mixing(numbers, 1);

    sum_coordinates(&mixed).ok_or("no zero among the numbers".into())
}

fn part2(numbers: &[Int]) -> Result<Int> {
    let decryption_key: Int = 811_589_153;
    let keyed_input: Vec<Int> = numbers.iter().map(|x| x * decryption_key).collect();
    let mixed = mixing(&keyed_input, 10);
    sum_coordinates(&mixed).ok_or("no zero among the numbers".into())
}

fn sum_coordinates(input: &[Int]) -> Option<Int> {
    let (zero_idx, _) = input.iter().enumerate().find(|(_, x)| **x == 0)?;
    let len = input.len();
    let value = [1000, 2000, 3000]
        .iter()
        .map(|val| (zero_idx + *val) % len)
        .map(|idx| input[idx])
        .sum::<Int>();
    Some(value)
}

fn mixing(input: &[Int], rounds: usize) -> Vec<Int> {
    let len = input.len();
    let mut order: Vec<usize> = (0..len).collect();

    for _ in 0..rounds {
        for (orig_idx, &value) in input.iter().enumerate() {
            if value == 0 {
                continue;
            }

            let current_pos = order.iter().position(|&p| p == orig_idx).unwrap();
            order.remove(current_pos);

            // Using i128 to safely handle the large decryption key values
            let mut new_pos = (current_pos as i128 + value as i128) % (len as i128 - 1);

            if new_pos < 0 {
                new_pos += len as i128 - 1;
            }

            order.insert(new_pos as usize, orig_idx);
        }
    }

    order.iter().map(|&orig_idx| input[orig_idx]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_1() -> Result<()> {
        assert_eq!(part1(&example_input())?, 3);
        Ok(())
    }

    fn example_input() -> Vec<Int> {
        vec![1, 2, -3, 3, -2, 0, 4]
    }
}

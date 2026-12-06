use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 9: Encoding Error", parse, part1, part2)
}

type Int = usize;

fn parse(input: &str) -> Result<Vec<Int>> {
    let lines = input.lines().collect::<Vec<_>>();
    Ok(algo::parse(&lines)?)
}

fn part1(numbers: &[Int]) -> Result<Int> {
    first_invalid_number(numbers, 25).ok_or("invalid number not found".into())
}

fn part2(numbers: &[Int]) -> Result<Int> {
    first_invalid_number(numbers, 25)
        .and_then(|target| encryption_weakness(numbers, target))
        .ok_or("encryption weakness not found".into())
}

fn first_invalid_number(numbers: &[Int], preamble: usize) -> Option<Int> {
    if numbers.len() <= preamble {
        return None;
    }
    for window in numbers.windows(preamble + 1) {
        let target = window[preamble];
        let mut is_valid = false;
        'c: for (i, a) in window.iter().enumerate() {
            for b in window.iter().skip(i + 1) {
                is_valid = *a + *b == target;
                if is_valid {
                    break 'c;
                }
            }
        }
        if !is_valid {
            return Some(target);
        }
    }
    None
}

fn encryption_weakness(numbers: &[Int], target: usize) -> Option<Int> {
    let len = numbers.len();
    if len < 2 {
        return None;
    }

    let mut sum = numbers[0] + numbers[1];
    let mut l = 0;
    let mut r = 1;

    while r < len {
        if sum == target {
            let slice = &numbers[l..=r];
            let (Some(smallest), Some(largest)) = (slice.iter().min(), slice.iter().max()) else {
                return None;
            };
            return Some(smallest + largest);
        }
        if sum > target {
            sum -= numbers[l];
            l += 1;
        } else {
            r += 1;
            sum += numbers.get(r)?;
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_1() {
        let numbers = [
            35, 20, 15, 25, 47, 40, 62, 55, 65, 95, 102, 117, 150, 182, 127, 219, 299, 277, 309,
            576,
        ];
        assert_eq!(first_invalid_number(&numbers, 5), Some(127));
    }

    #[test]
    fn case_2() {
        let numbers = [
            35, 20, 15, 25, 47, 40, 62, 55, 65, 95, 102, 117, 150, 182, 127, 219, 299, 277, 309,
            576,
        ];
        assert_eq!(encryption_weakness(&numbers, 127), Some(62));
    }
}

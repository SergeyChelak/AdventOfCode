use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 9: Mirage Maintenance", parse, part1, part2)
}

type Int = i64;

fn parse(input: &str) -> Result<Vec<Vec<Int>>> {
    input
        .lines()
        .map(|s| {
            let history = s
                .split_whitespace()
                .map(|val| {
                    val.parse::<Int>()
                        .map_err(|_| format!("int value is expected instead of `{val}`"))
                })
                .collect::<std::result::Result<Vec<_>, _>>()?;
            if history.is_empty() {
                return Err("a line without values".into());
            }
            Ok(history)
        })
        .collect()
}

fn part1(histories: &[Vec<Int>]) -> Result<Int> {
    Ok(histories.iter().map(|arr| predict(arr)).sum::<Int>())
}

fn part2(histories: &[Vec<Int>]) -> Result<Int> {
    let sum = histories
        .iter()
        .map(|arr| predict_backward(arr))
        .sum::<Int>();
    Ok(sum)
}

fn predict(arr: &[Int]) -> Int {
    let mut acc = 0;
    let mut cur = arr;
    let mut out: Vec<Int>;
    loop {
        let len = cur.len();
        acc += cur[len - 1];
        out = cur
            .iter()
            .take(len - 1)
            .zip(cur.iter().skip(1))
            .map(|(a, b)| *b - *a)
            .collect::<Vec<Int>>();
        if out.iter().all(|x| *x == 0) {
            break;
        }
        cur = &out;
    }
    acc
}

fn predict_backward(arr: &[Int]) -> Int {
    let mut acc = 0;
    let mut cur = arr;
    let mut out: Vec<Int>;
    loop {
        let len = cur.len();
        acc += cur[0];
        out = cur
            .iter()
            .take(len - 1)
            .zip(cur.iter().skip(1))
            .map(|(a, b)| *a - *b)
            .collect::<Vec<Int>>();
        if out.iter().all(|x| *x == 0) {
            break;
        }
        cur = &out;
    }
    acc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex1() {
        assert_eq!(predict(&[0, 3, 6, 9, 12, 15]), 18);
        assert_eq!(predict(&[1, 3, 6, 10, 15, 21]), 28);
        assert_eq!(predict(&[10, 13, 16, 21, 30, 45]), 68);
    }

    #[test]
    fn ex2() -> Result<()> {
        #[rustfmt::skip]
        let input = [
            "0 3 6 9 12 15",
            "1 3 6 10 15 21",
            "10 13 16 21 30 45",
        ];
        let histories = parse(&input.join("\n"))?;
        assert_eq!(part2(&histories)?, 2);
        Ok(())
    }
}

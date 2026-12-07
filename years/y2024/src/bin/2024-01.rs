use algo::Counter;
use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 1: Historian Hysteria", parse, part1, part2)
}

type Int = i32;

struct Lists {
    list_a: Vec<Int>,
    list_b: Vec<Int>,
}

fn parse(input: &str) -> Result<Lists> {
    let lines = input.lines().collect::<Vec<_>>();
    let mut list_a = Vec::<Int>::with_capacity(lines.len());
    let mut list_b = Vec::<Int>::with_capacity(lines.len());
    for line in lines {
        let mut split = line.split_whitespace().map(|x| x.parse::<Int>());
        let (Some(Ok(a)), Some(Ok(b))) = (split.next(), split.next()) else {
            return Err(format!("unknown pair of numbers `{line}`").into());
        };
        list_a.push(a);
        list_b.push(b);
    }
    Ok(Lists { list_a, list_b })
}

fn part1(lists: &Lists) -> Result<u32> {
    let mut a_sorted = lists.list_a.clone();
    a_sorted.sort();
    let mut b_sorted = lists.list_b.clone();
    b_sorted.sort();

    let distance = a_sorted
        .iter()
        .zip(b_sorted.iter())
        .map(|(a, b)| a.abs_diff(*b))
        .sum::<u32>();
    Ok(distance)
}

fn part2(lists: &Lists) -> Result<Int> {
    let times = lists.list_b.iter().copied().collect::<Counter<_>>();
    let mut sum = 0;
    for x in &lists.list_a {
        sum += *x * times.get(x) as Int
    }
    Ok(sum)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_01() -> Result<()> {
        let lists = example()?;
        assert_eq!(part1(&lists)?, 11);
        Ok(())
    }

    #[test]
    fn case_02() -> Result<()> {
        let lists = example()?;
        assert_eq!(part2(&lists)?, 31);
        Ok(())
    }

    fn example() -> Result<Lists> {
        #[rustfmt::skip]
        let input = [
            "3   4",
            "4   3",
            "2   5",
            "1   3",
            "3   9",
            "3   3",
        ];
        parse(&input.join("\n"))
    }
}

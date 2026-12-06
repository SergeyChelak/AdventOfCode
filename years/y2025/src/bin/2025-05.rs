use algo::PlainInterval;
use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 5: Cafeteria", parse, part1, part2)
}

type Int = usize;
type RangeInt = PlainInterval<Int>;

struct Database {
    ranges: Vec<RangeInt>,
    ingredients: Vec<Int>,
}

fn parse(data: &str) -> Result<Database> {
    let (ranges, ingredients) = data
        .split_once("\n\n")
        .ok_or("no empty line between ranges and ingredients")?;
    let ranges = ranges
        .split('\n')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(parse_range)
        .collect::<Result<Vec<_>>>()?;

    let ingredients = ingredients
        .split('\n')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|s| Ok(s.parse::<Int>()?))
        .collect::<Result<Vec<_>>>()?;
    Ok(Database {
        ranges,
        ingredients,
    })
}

fn parse_range(s: &str) -> Result<RangeInt> {
    let (start, end) = s
        .split_once('-')
        .ok_or_else(|| format!("unknown range `{s}`"))?;
    Ok(RangeInt::new(start.parse::<Int>()?, end.parse::<Int>()?))
}

fn part1(database: &Database) -> Result<usize> {
    let fresh = database
        .ingredients
        .iter()
        .filter(|elem| database.ranges.iter().any(|rng| rng.close_contain(**elem)))
        .count();
    Ok(fresh)
}

fn part2(database: &Database) -> Result<Int> {
    let mut ranges = database.ranges.clone();
    loop {
        let mut intersection: Option<Intersection> = None;
        'search: for (f, first) in ranges.iter().enumerate() {
            for (s, second) in ranges.iter().enumerate().skip(f + 1) {
                let Some(merged) = first.union(second) else {
                    continue;
                };
                intersection = Some(Intersection {
                    first: f,
                    second: s,
                    merged,
                });
                break 'search;
            }
        }
        let Some(intersection) = intersection else {
            break;
        };

        swap_with_last_and_remove(&mut ranges, intersection.second);
        swap_with_last_and_remove(&mut ranges, intersection.first);
        ranges.push(intersection.merged);
    }

    Ok(ranges.iter().map(|r| r.end - r.begin + 1).sum::<Int>())
}

struct Intersection {
    first: usize,
    second: usize,
    merged: RangeInt,
}

fn swap_with_last_and_remove<T>(arr: &mut Vec<T>, index: usize) {
    if arr.is_empty() {
        return;
    }
    let last_idx = arr.len() - 1;
    arr.swap(index, last_idx);
    arr.pop();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_1() -> Result<()> {
        assert_eq!(part1(&example()?)?, 3);
        Ok(())
    }

    #[test]
    fn case_2() -> Result<()> {
        assert_eq!(part2(&example()?)?, 14);
        Ok(())
    }

    fn example() -> Result<Database> {
        let input = "3-5
        10-14
        16-20
        12-18

        1
        5
        8
        11
        17
        32
";
        parse(input)
    }
}

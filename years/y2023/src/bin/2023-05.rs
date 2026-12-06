use algo::PlainInterval;
use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run(
        "Day 5: If You Give A Seed A Fertilizer",
        parse,
        part1,
        part2,
    )
}

#[derive(Clone)]
struct MapItem {
    src_start: Int,
    dest_start: Int,
    length: Int,
}

type Int = u64;
type Interval = PlainInterval<Int>;

impl MapItem {
    fn source(&self) -> Interval {
        Interval::new(self.src_start, self.src_start + self.length - 1)
    }

    fn convert(&self, interval: &Interval) -> Interval {
        Interval::new(
            interval.begin - self.src_start + self.dest_start,
            interval.end - self.src_start + self.dest_start,
        )
    }
}

/// Converts intervals with one map: the parts covered by map items are moved, the rest stays.
fn convert(map: &[MapItem], intervals: Vec<Interval>) -> Vec<Interval> {
    let mut converted = Vec::new();
    let mut pending = intervals;
    for item in map.iter().filter(|item| item.length > 0) {
        let source = item.source();
        let mut uncovered = Vec::new();
        for interval in pending {
            let Some(common) = interval.intersection(&source) else {
                uncovered.push(interval);
                continue;
            };
            converted.push(item.convert(&common));
            if interval.begin < common.begin {
                uncovered.push(Interval::new(interval.begin, common.begin - 1));
            }
            if common.end < interval.end {
                uncovered.push(Interval::new(common.end + 1, interval.end));
            }
        }
        pending = uncovered;
    }
    converted.extend(pending);
    converted
}

struct Almanac {
    seeds: Vec<Int>,
    mapping: Vec<Vec<MapItem>>,
}

fn parse(input: &str) -> Result<Almanac> {
    let lines = input.lines().collect::<Vec<_>>();
    let parse_nums = |s: &str| -> Result<Vec<Int>> {
        s.split_whitespace()
            .map(|x| {
                x.parse::<Int>()
                    .map_err(|_| format!("number is expected instead of `{x}`").into())
            })
            .collect()
    };

    let seeds = {
        let (_, nums) = lines
            .first()
            .and_then(|line| line.split_once(": "))
            .ok_or("seeds should be at 1st line")?;

        parse_nums(nums)?
    };

    let mut map: Vec<Vec<MapItem>> = Vec::new();
    let mut mapping: Vec<MapItem> = Vec::new();
    for s in lines.iter().skip(1) {
        if s.is_empty() {
            if !mapping.is_empty() {
                map.push(mapping.clone());
            }
            continue;
        }
        if s.contains("-to-") {
            mapping = Vec::new();
            continue;
        }
        let nums = parse_nums(s)?;
        if nums.len() != 3 {
            return Err(format!("invalid map parameters count in `{s}`").into());
        }
        let item = MapItem {
            dest_start: nums[0],
            src_start: nums[1],
            length: nums[2],
        };
        mapping.push(item);
    }
    map.push(mapping);
    Ok(Almanac {
        seeds,
        mapping: map,
    })
}

fn lowest_location(mapping: &[Vec<MapItem>], seeds: Vec<Interval>) -> Option<Int> {
    mapping
        .iter()
        .fold(seeds, |intervals, map| convert(map, intervals))
        .iter()
        .map(|interval| interval.begin)
        .min()
}

fn part1(almanac: &Almanac) -> Result<Int> {
    let seeds = almanac
        .seeds
        .iter()
        .map(|seed| Interval::new(*seed, *seed))
        .collect();
    lowest_location(&almanac.mapping, seeds).ok_or("no seeds".into())
}

fn part2(almanac: &Almanac) -> Result<Int> {
    let seeds = almanac
        .seeds
        .as_chunks::<2>()
        .0
        .iter()
        .filter(|[_, length]| *length > 0)
        .map(|[start, length]| Interval::new(*start, start + length - 1))
        .collect();
    lowest_location(&almanac.mapping, seeds).ok_or("no seed ranges".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex1() -> Result<()> {
        assert_eq!(35, part1(&example()?)?);
        Ok(())
    }

    #[test]
    fn ex2() -> Result<()> {
        assert_eq!(46, part2(&example()?)?);
        Ok(())
    }

    fn example() -> Result<Almanac> {
        let inp = [
            "seeds: 79 14 55 13",
            "",
            "seed-to-soil map:",
            "50 98 2",
            "52 50 48",
            "",
            "soil-to-fertilizer map:",
            "0 15 37",
            "37 52 2",
            "39 0 15",
            "",
            "fertilizer-to-water map:",
            "49 53 8",
            "0 11 42",
            "42 0 7",
            "57 7 4",
            "",
            "water-to-light map:",
            "88 18 7",
            "18 25 70",
            "",
            "light-to-temperature map:",
            "45 77 23",
            "81 45 19",
            "68 64 13",
            "",
            "temperature-to-humidity map:",
            "0 69 1",
            "1 0 69",
            "",
            "humidity-to-location map:",
            "60 56 37",
            "56 93 4",
        ];
        parse(&inp.join("\n"))
    }
}

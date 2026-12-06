use algo::PlainInterval;
use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 17: Trick Shot", parse, part1, part2)
}

type Int = isize;
type Interval = PlainInterval<Int>;

fn interval(value: &str) -> Result<Interval> {
    let (_, rng) = value
        .split_once('=')
        .ok_or_else(|| format!("unknown interval `{value}`"))?;
    Ok(Interval::parse(rng, "..")?)
}

struct TargetArea {
    x_range: Interval,
    y_range: Interval,
}

fn parse(data: &str) -> Result<TargetArea> {
    // target area: x=156..202, y=-110..-69
    let unknown = || format!("unknown target area `{}`", data.trim());
    let data = data.strip_prefix("target area: ").ok_or_else(unknown)?;
    let (x_rng, y_rng) = data.trim().split_once(", ").ok_or_else(unknown)?;
    Ok(TargetArea {
        x_range: interval(x_rng)?,
        y_range: interval(y_rng)?,
    })
}

fn part1(area: &TargetArea) -> Result<Int> {
    let y = area.y_range.begin;
    Ok(y * (y + 1) / 2)
}

fn part2(area: &TargetArea) -> Result<usize> {
    let mut count = 0;
    for vy in area.y_range.begin..=1 - area.y_range.begin {
        for vx in 0..=area.x_range.end {
            let (mut x, mut y) = (0, 0);

            for t in 0.. {
                y += vy - t;
                if y < area.y_range.begin {
                    break;
                }
                if vx > t {
                    x += vx - t;
                }
                if area.x_range.close_contain(x) && area.y_range.close_contain(y) {
                    count += 1;
                    break;
                }
            }
        }
    }

    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case2() -> Result<()> {
        let area = parse("target area: x=20..30, y=-10..-5")?;
        assert_eq!(part2(&area)?, 112);
        Ok(())
    }
}

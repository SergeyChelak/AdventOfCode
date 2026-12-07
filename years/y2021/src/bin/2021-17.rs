use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 17: Trick Shot", parse, part1, part2)
}

type Int = isize;
type Interval = algo::Interval<Int>;

struct TargetArea {
    x_range: Interval,
    y_range: Interval,
}

fn parse(data: &str) -> Result<TargetArea> {
    // target area: x=156..202, y=-110..-69
    let [x_start, x_end, y_start, y_end]: [Int; 4] = parsing::exact_numbers(data)?;
    Ok(TargetArea {
        x_range: Interval::new(x_start, x_end),
        y_range: Interval::new(y_start, y_end),
    })
}

fn part1(area: &TargetArea) -> Result<Int> {
    let y = area.y_range.start;
    Ok(y * (y + 1) / 2)
}

fn part2(area: &TargetArea) -> Result<usize> {
    let mut count = 0;
    for vy in area.y_range.start..=1 - area.y_range.start {
        for vx in 0..=area.x_range.end {
            let (mut x, mut y) = (0, 0);

            for t in 0.. {
                y += vy - t;
                if y < area.y_range.start {
                    break;
                }
                if vx > t {
                    x += vx - t;
                }
                if area.x_range.contains(&x) && area.y_range.contains(&y) {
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

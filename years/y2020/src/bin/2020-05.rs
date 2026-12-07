use algo::Point2d;
use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 5: Binary Boarding", parse, part1, part2)
}

fn parse(input: &str) -> Result<Vec<Position>> {
    Ok(parsing::lines_with(input, position)?)
}

fn part1(positions: &[Position]) -> Result<usize> {
    positions
        .iter()
        .map(seat)
        .max()
        .ok_or("no boarding passes".into())
}

fn part2(positions: &[Position]) -> Result<usize> {
    let max = 1usize << 10;
    let mut seats = vec![false; max];
    positions.iter().map(seat).for_each(|idx| seats[idx] = true);
    for i in 1..max - 1 {
        if seats[i] {
            continue;
        }
        if seats[i - 1] && seats[i + 1] {
            return Ok(i);
        }
    }
    Err("no free seat between two taken ones".into())
}

type Position = Point2d<usize>;

fn seat(position: &Position) -> usize {
    position.x + position.y * 8
}

fn position(value: &str) -> Result<Position> {
    let convert = |s: &str| -> Result<usize> {
        let mut result = 0;
        for ch in s.chars() {
            result <<= 1;
            match ch {
                'F' | 'L' => continue,
                'B' | 'R' => result |= 1,
                _ => return Err(format!("unknown letter `{ch}`").into()),
            }
        }
        Ok(result)
    };
    let (row, col) = value
        .split_at_checked(7)
        .filter(|_| value.len() == 10)
        .ok_or("a boarding pass is 7 letters of a row and 3 letters of a column")?;
    Ok(Position {
        x: convert(col)?,
        y: convert(row)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_examples() {
        [
            ("FBFBBFFRLR", Position::new(5, 44), 357),
            ("BFFFBBFRRR", Position::new(7, 70), 567),
            ("FFFBBBFRRR", Position::new(7, 14), 119),
            ("BBFFBBFRLL", Position::new(4, 102), 820),
        ]
        .into_iter()
        .for_each(|(s, val, seat_id)| {
            let p = position(s).unwrap();
            assert_eq!(p, val);
            assert_eq!(seat_id, seat(&p));
        });
    }
}

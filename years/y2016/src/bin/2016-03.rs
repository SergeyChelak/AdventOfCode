use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 3: Squares With Three Sides", parse, part1, part2)
}

type Sides = [i32; 3];

fn parse(input: &str) -> Result<Vec<Sides>> {
    let rows = parsing::lines_with(input, |line| -> Result<Sides> {
        let sides = parsing::numbers(line)?;
        Sides::try_from(sides).map_err(|_| "a triangle has three sides".into())
    })?;
    Ok(rows)
}

fn part1(rows: &[Sides]) -> Result<usize> {
    let count = rows
        .iter()
        .filter(|&sides| is_possible_triangle(sides))
        .count();
    Ok(count)
}

fn part2(rows: &[Sides]) -> Result<usize> {
    let len = rows.len();
    if len.is_multiple_of(3) {
        let mut count = 0usize;
        for i in (0..len).step_by(3) {
            let a = rows[i];
            let b = rows[i + 1];
            let c = rows[i + 2];
            for j in 0..3 {
                if is_possible_triangle(&[a[j], b[j], c[j]]) {
                    count += 1;
                }
            }
        }
        Ok(count)
    } else {
        Err("the number of lines is not a multiple of three".into())
    }
}

fn is_possible_triangle(sides: &[i32; 3]) -> bool {
    sides[0] + sides[1] > sides[2]
        && sides[0] + sides[2] > sides[1]
        && sides[1] + sides[2] > sides[0]
}

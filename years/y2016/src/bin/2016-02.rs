use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 2: Bathroom Security", parse, part1, part2)
}

fn parse(input: &str) -> Result<Vec<String>> {
    Ok(input.lines().map(str::to_string).collect())
}

fn part1(lines: &[String]) -> Result<String> {
    let mut pos = (1, 1);
    let mut output = String::new();
    for line in lines {
        let (r, c) = line.chars().try_fold(pos, |(r, c), ch| match ch {
            'L' => Ok((r, 0.max(c - 1))),
            'R' => Ok((r, 2.min(c + 1))),
            'U' => Ok((0.max(r - 1), c)),
            'D' => Ok((2.min(r + 1), c)),
            _ => Err(format!("unexpected char `{ch}`")),
        })?;
        pos = (r, c);
        let val = r * 3 + c + 1;
        output.push_str(&val.to_string());
    }
    Ok(output)
}

fn part2(lines: &[String]) -> Result<String> {
    let x = '\0';
    let keypad = [
        vec![x, x, '1', x, x],
        vec![x, '2', '3', '4', x],
        vec!['5', '6', '7', '8', '9'],
        vec![x, 'A', 'B', 'C', x],
        vec![x, x, 'D', x, x],
    ];
    let range = 0..keypad.len() as i32;
    let mut output = String::new();
    let mut pos = (2, 0);
    for line in lines {
        for ch in line.chars() {
            let (mut r, mut c) = pos;
            match ch {
                'L' => c -= 1,
                'R' => c += 1,
                'U' => r -= 1,
                'D' => r += 1,
                _ => return Err(format!("unexpected char `{ch}`").into()),
            };
            if range.contains(&r) && range.contains(&c) && keypad[r as usize][c as usize] != x {
                pos = (r, c);
            }
        }
        output.push(keypad[pos.0 as usize][pos.1 as usize]);
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn demo_case1() -> Result<()> {
        let lines = example_input();
        assert_eq!(part1(&lines)?, "1985");
        Ok(())
    }

    #[test]
    fn demo_case2() -> Result<()> {
        let lines = example_input();
        assert_eq!(part2(&lines)?, "5DB3");
        Ok(())
    }

    fn example_input() -> Vec<String> {
        vec![
            String::from("ULL"),
            String::from("RRDDD"),
            String::from("LURDL"),
            String::from("UUUUD"),
        ]
    }
}

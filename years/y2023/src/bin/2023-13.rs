use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 13: Point of Incidence", parse, part1, part2)
}

type Pattern = Vec<Vec<char>>;

fn parse(input: &str) -> Result<Vec<Pattern>> {
    input.split("\n\n").map(parse_pattern).collect()
}

fn parse_pattern(block: &str) -> Result<Pattern> {
    let lines = block.split_whitespace().collect::<Vec<_>>();
    let chars = lines
        .iter()
        .map(|s| s.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let cols = chars.first().ok_or("empty pattern")?.len();
    if chars.iter().any(|row| row.len() != cols) {
        return Err("lines of different length".into());
    }
    Ok(chars)
}

fn calculate(patterns: &[Pattern], reflection_line: &dyn Fn(&[Vec<char>]) -> usize) -> usize {
    let mut total_above = 0usize;
    let mut total_left = 0usize;
    for chars in patterns {
        total_above += reflection_line(chars);
        total_left += reflection_line(&transpose(chars));
    }
    total_left + 100 * total_above
}

fn part1(patterns: &[Pattern]) -> Result<usize> {
    Ok(calculate(patterns, &mirror_reflection_line))
}

fn part2(patterns: &[Pattern]) -> Result<usize> {
    Ok(calculate(patterns, &smudge_reflection_line))
}

fn mirror_reflection_line(block: &[Vec<char>]) -> usize {
    for i in 1..block.len() {
        let above = block[..i].iter().rev().cloned().collect::<Vec<_>>();
        let below = &block[i..];
        let len = above.len().min(below.len());
        let above = &above[..len];
        let below = &below[..len];
        if above == below {
            return i;
        }
    }
    0
}

fn smudge_reflection_line(block: &[Vec<char>]) -> usize {
    for i in 1..block.len() {
        let above = block[..i].iter().rev().cloned().collect::<Vec<_>>();
        let below = &block[i..];

        let sum = above
            .iter()
            .zip(below.iter())
            .map(|(vec_a, vec_b)| {
                vec_a
                    .iter()
                    .zip(vec_b.iter())
                    .filter(|(a, b)| **a != **b)
                    .count()
            })
            .sum::<usize>();
        if sum == 1 {
            return i;
        }
    }
    0
}

#[allow(clippy::needless_range_loop)]
fn transpose(inp: &[Vec<char>]) -> Vec<Vec<char>> {
    let inp_rows = inp.len();
    let inp_cols = inp[0].len();
    let mut result = vec![vec!['\0'; inp_rows]; inp_cols];
    for row in 0..inp_rows {
        for col in 0..inp_cols {
            result[col][row] = inp[row][col];
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex1() -> Result<()> {
        let input = [
            "#.##..##.",
            "..#.##.#.",
            "##......#",
            "##......#",
            "..#.##.#.",
            "..##..##.",
            "#.#.##.#.",
            "",
            "#...##..#",
            "#....#..#",
            "..##..###",
            "#####.##.",
            "#####.##.",
            "..##..###",
            "#....#..#",
        ]
        .join("\n");
        let patterns = parse(&input)?;
        assert_eq!(part1(&patterns)?, 405);
        Ok(())
    }
}

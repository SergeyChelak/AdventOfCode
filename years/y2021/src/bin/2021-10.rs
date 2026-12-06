use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 10: Syntax Scoring", parse, part1, part2)
}

type Chars = Vec<char>;

fn parse(input: &str) -> Result<Vec<Chars>> {
    input
        .lines()
        .map(|s| {
            if let Some(ch) = s.chars().find(|ch| !"()[]{}<>".contains(*ch)) {
                return Err(format!("unknown bracket `{ch}`").into());
            }
            Ok(s.chars().collect::<Chars>())
        })
        .collect()
}

fn part1(lines: &[Chars]) -> Result<usize> {
    let points = lines
        .iter()
        .map(get_error_points)
        .map(|(val, _)| val)
        .sum::<usize>();
    Ok(points)
}

fn part2(lines: &[Chars]) -> Result<usize> {
    let mut result = lines
        .iter()
        .filter_map(autocomplete_score)
        .collect::<Vec<_>>();
    result.sort();
    let middle = result.get(result.len() / 2).ok_or("no incomplete lines")?;
    Ok(*middle)
}

fn autocomplete_score(input: &Chars) -> Option<usize> {
    let chars = autocomplete(input)?;
    let value = chars.iter().fold(0usize, |acc, ch| {
        acc * 5
            + match *ch {
                ')' => 1,
                ']' => 2,
                '}' => 3,
                '>' => 4,
                _ => unreachable!(),
            }
    });
    Some(value)
}

fn autocomplete(input: &Chars) -> Option<Chars> {
    let (err, stack) = get_error_points(input);
    if err > 0 {
        return None;
    }
    let completion = stack.iter().rev().map(|ch| opposite_bracket(*ch)).collect();
    Some(completion)
}

fn get_error_points(input: &Chars) -> (usize, Vec<char>) {
    let mut stack = Vec::with_capacity(input.len());
    let open = ['[', '(', '{', '<'];
    for ch in input {
        if open.contains(ch) {
            stack.push(*ch);
            continue;
        }
        let Some(peek) = stack.last() else {
            return (error_points(*ch), stack);
        };
        if *peek == opposite_bracket(*ch) {
            stack.pop();
        } else {
            return (error_points(*ch), stack);
        }
    }
    (0, stack)
}

fn error_points(ch: char) -> usize {
    match ch {
        ')' => 3,
        ']' => 57,
        '}' => 1197,
        '>' => 25137,
        _ => unreachable!(),
    }
}

fn opposite_bracket(ch: char) -> char {
    match ch {
        '{' => '}',
        '}' => '{',
        '(' => ')',
        ')' => '(',
        '[' => ']',
        ']' => '[',
        '<' => '>',
        '>' => '<',
        _ => unreachable!(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn autocomplete_example() {
        let result = autocomplete(&"[({(<(())[]>[[{[]{<()<>>".chars().collect());
        assert_eq!(result, Some("}}]])})]".chars().collect::<Vec<_>>()));
    }

    #[test]
    fn autocomplete_score_example() {
        let result = autocomplete_score(&"<{([{{}}[<[[[<>{}]]]>[]]".chars().collect());
        assert_eq!(result, Some(294));
    }
}

use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 14: Chocolate Charts", parse, part1, part2)
}

fn parse(input: &str) -> Result<usize> {
    let recipes = input.trim_end();
    recipes
        .parse::<usize>()
        .map_err(|_| format!("a number of recipes is expected, not `{recipes}`").into())
}

fn part1(recipes: &usize) -> Result<String> {
    Ok(produce_recipes(*recipes))
}

fn part2(recipes: &usize) -> Result<usize> {
    Ok(count_recipes(&recipes.to_string()))
}

fn produce_recipes(count: usize) -> String {
    let mut scoreboard: Vec<usize> = Vec::with_capacity(10_000);
    scoreboard.push(3);
    scoreboard.push(7);
    let mut pos_a = 0;
    let mut pos_b = 1;
    loop {
        let sum = scoreboard[pos_a] + scoreboard[pos_b];
        if sum > 9 {
            scoreboard.push(sum / 10);
            scoreboard.push(sum % 10);
        } else {
            scoreboard.push(sum);
        }
        let len = scoreboard.len();
        if len >= 10 + count {
            break;
        }
        pos_a = (pos_a + scoreboard[pos_a] + 1) % len;
        pos_b = (pos_b + scoreboard[pos_b] + 1) % len;
    }
    scoreboard
        .iter()
        .skip(count)
        .take(10)
        .map(|val| val.to_string())
        .collect::<String>()
}

fn count_recipes(target: &str) -> usize {
    let mut scoreboard: Vec<usize> = Vec::with_capacity(100_000);
    scoreboard.push(3);
    scoreboard.push(7);
    let mut pos_a = 0;
    let mut pos_b = 1;
    let target_len = target.len();
    let target_digits = target
        .chars()
        .map(|ch| ch.to_digit(10).unwrap() as usize)
        .collect::<Vec<usize>>();
    'outer: loop {
        let sum = scoreboard[pos_a] + scoreboard[pos_b];
        let mut new_digits = 1usize;
        if sum > 9 {
            new_digits += 1;
            scoreboard.push(sum / 10);
            scoreboard.push(sum % 10);
        } else {
            scoreboard.push(sum);
        }
        let len = scoreboard.len();
        pos_a = (pos_a + scoreboard[pos_a] + 1) % len;
        pos_b = (pos_b + scoreboard[pos_b] + 1) % len;
        if len >= target_len {
            for skips in 0..new_digits {
                let equals = target_digits
                    .iter()
                    .rev()
                    .zip(scoreboard.iter().rev().skip(skips).take(target_len))
                    .fold(true, |acc, (a, b)| acc && (*a == *b));
                if equals {
                    break 'outer len - target_len - skips;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex1() {
        assert_eq!(produce_recipes(9), "5158916779".to_string());
        assert_eq!(produce_recipes(5), "0124515891".to_string());
        assert_eq!(produce_recipes(18), "9251071085".to_string());
        assert_eq!(produce_recipes(2018), "5941429882".to_string());
    }

    #[test]
    fn ex2() {
        assert_eq!(count_recipes("51589"), 9);
        assert_eq!(count_recipes("01245"), 5);
        assert_eq!(count_recipes("92510"), 18);
        assert_eq!(count_recipes("59414"), 2018);
    }
}

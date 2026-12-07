use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 6: Custom Customs", launcher::text, part1, part2)
}

fn question_count(answers: &str, criteria: impl Fn(&str) -> usize) -> usize {
    answers.split("\n\n").map(criteria).sum::<usize>()
}

fn part1(answers: &str) -> Result<usize> {
    Ok(question_count(answers, anyone_question_count))
}

fn part2(answers: &str) -> Result<usize> {
    Ok(question_count(answers, everyone_question_count))
}

fn anyone_question_count(s: &str) -> usize {
    let mut in_use = [false; 26];
    for ch in s.chars() {
        match ch {
            'a'..='z' => {
                let idx = ch as u8 - b'a';
                in_use[idx as usize] = true;
            }
            _ => continue,
        }
    }
    in_use.iter().filter(|x| **x).count()
}

fn everyone_question_count(s: &str) -> usize {
    let mut in_use = [0usize; 26];
    let mut target = 1;
    for ch in s.trim().chars() {
        match ch {
            'a'..='z' => {
                let idx = ch as u8 - b'a';
                in_use[idx as usize] += 1;
            }
            '\n' => target += 1,
            _ => continue,
        }
    }
    in_use.into_iter().filter(|x| *x == target).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_2() -> Result<()> {
        let input = "abc

a
b
c

ab
ac

a
a
a
a

b";
        assert_eq!(part2(input)?, 6);
        Ok(())
    }
}

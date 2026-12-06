use algo::{Transformable2d, Vec2};
use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 5: Supply Stacks", parse, part1, part2)
}

#[derive(Debug, Clone, PartialEq)]
struct Command {
    count: usize,
    from: usize,
    to: usize,
}

struct Rearrangement {
    stacks: Vec2<char>,
    commands: Vec<Command>,
}

fn parse(data: &str) -> Result<Rearrangement> {
    let (stacks, commands) = data
        .split_once("\n\n")
        .ok_or("no empty line between stacks and commands")?;
    let stacks = parse_stacks(stacks)?;
    let commands = parse_commands(commands)?;
    if commands
        .iter()
        .any(|cmd| cmd.from >= stacks.len() || cmd.to >= stacks.len())
    {
        return Err("a command names a stack that does not exist".into());
    }
    Ok(Rearrangement { stacks, commands })
}

fn parse_stacks(data: &str) -> Result<Vec2<char>> {
    let rows = data
        .split('\n')
        .map(|row| row.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();
    if rows.iter().any(|row| row.len() != rows[0].len()) {
        return Err("lines of the stacks have different length".into());
    }
    let stacks = rows
        .transposed()
        .flipped_horizontally()
        .into_iter()
        .filter_map(|chars| {
            if chars.first().map(|ch| ch.is_ascii_digit()) != Some(true) {
                return None;
            }
            Some(
                chars[1..]
                    .iter()
                    .filter(|ch| !ch.is_ascii_whitespace())
                    .cloned()
                    .collect(),
            )
        })
        .collect::<Vec<_>>();
    Ok(stacks)
}

fn parse_commands(data: &str) -> Result<Vec<Command>> {
    let commands = parsing::lines_with(data, |line| -> Result<Command> {
        let [count, from, to]: [usize; 3] = parsing::exact_numbers(line)?;
        let index = |stack: usize| stack.checked_sub(1).ok_or("stacks are numbered from 1");
        Ok(Command {
            count,
            from: index(from)?,
            to: index(to)?,
        })
    })?;
    Ok(commands)
}

fn part1(rearrangement: &Rearrangement) -> Result<String> {
    let mut stacks = rearrangement.stacks.clone();
    for cmd in rearrangement.commands.iter() {
        for _ in 0..cmd.count {
            let value = stacks[cmd.from]
                .pop()
                .ok_or("more crates to move than a stack has")?;
            stacks[cmd.to].push(value);
        }
    }
    Ok(top_chars(&stacks))
}

fn part2(rearrangement: &Rearrangement) -> Result<String> {
    let mut stacks = rearrangement.stacks.clone();
    for cmd in rearrangement.commands.iter() {
        let mut tail = stacks[cmd.from]
            .iter()
            .rev()
            .take(cmd.count)
            .rev()
            .cloned()
            .collect::<Vec<_>>();
        stacks[cmd.to].append(&mut tail);

        let len = stacks[cmd.from].len();
        let rest = len
            .checked_sub(cmd.count)
            .ok_or("more crates to move than a stack has")?;
        stacks[cmd.from].truncate(rest);
    }
    Ok(top_chars(&stacks))
}

fn top_chars(stacks: &Vec2<char>) -> String {
    stacks
        .iter()
        .filter_map(|arr| arr.last())
        .collect::<String>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_command() -> Result<()> {
        let input = "move 1 from 2 to 3";
        let arr = parse_commands(input)?;
        assert_eq!(
            arr,
            vec![Command {
                count: 1,
                from: 1,
                to: 2
            }]
        );
        Ok(())
    }
}

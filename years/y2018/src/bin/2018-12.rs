use launcher::{ExitCode, Result};

use std::collections::HashMap;

fn main() -> ExitCode {
    launcher::run("Day 12: Subterranean Sustainability", parse, part1, part2)
}

type Chars = Vec<char>;
type MutationMap = HashMap<Chars, char>;

struct Pots {
    initial_state: Chars,
    mutations: MutationMap,
}

fn parse(input: &str) -> Result<Pots> {
    let input = input.lines().collect::<Vec<_>>();
    let [first, _, lines @ ..] = input.as_slice() else {
        return Err("an initial state, an empty line and mutations are expected".into());
    };
    let (_, initial_state) = first
        .split_once(": ")
        .ok_or_else(|| format!("unknown initial state `{first}`"))?;
    let initial_state = initial_state.chars().collect::<Chars>();
    let mut mutations: MutationMap = HashMap::new();
    for s in lines {
        let unknown = || format!("unknown mutation `{s}`");
        let (pattern, output) = s.split_once(" => ").ok_or_else(unknown)?;
        let pattern = pattern.chars().collect::<Chars>();
        let output = output.parse::<char>().map_err(|_| unknown())?;
        mutations.insert(pattern, output);
    }
    Ok(Pots {
        initial_state,
        mutations,
    })
}

fn calculate(pots: &Pots, steps: usize) -> isize {
    // initialize
    const SIZE: usize = 200;
    const SPACER: isize = 4;
    let mut offset = 0isize;
    let mut count = pots.initial_state.len();

    let mut state = vec!['.'; SIZE];
    let mut buffer = state.clone();

    pots.initial_state
        .iter()
        .enumerate()
        .for_each(|(i, val)| state[i] = *val);

    let mut loops: HashMap<String, isize> = HashMap::new();
    //
    for step in 0..steps {
        // align pots
        let prefix_dots = prefix_dots_count(&state);
        let suffix_dots = suffix_dots_count(&state, count);

        let mut state_i = 0usize;
        let mut buf_i = 0usize;

        let delta = prefix_dots.abs_diff(SPACER) as isize;
        let mut new_count = count;
        if prefix_dots > SPACER {
            offset += delta;
            state_i = delta as usize;
            new_count -= delta as usize;
        } else {
            offset -= delta;
            buf_i = delta as usize;
            new_count += delta as usize;
        }

        for _ in 0..count {
            buffer[buf_i] = state[state_i];
            buf_i += 1;
            state_i += 1;
        }

        count = new_count;
        if suffix_dots < SPACER {
            count += suffix_dots.abs_diff(SPACER);
        }

        // This is a hack that allows to pass the challenge
        // Theoretically, the loop may include the range of elements
        // and this calculation logic will fail at all
        {
            let pattern = &buffer[0..count].iter().collect::<String>();
            if let Some(offset_prev) = loops.get(pattern) {
                let delta = offset - offset_prev;
                offset += (steps - step - 1) as isize * delta;
                break;
            } else {
                loops.insert(pattern.to_owned(), offset);
            }
        }

        // clear array for the next state
        state.iter_mut().for_each(|ch| *ch = '.');

        // mutate
        for i in 0..count {
            let s = &buffer[i..i + 5];
            if let Some(val) = pots.mutations.get(s) {
                state[i + 2] = *val;
            }
        }
    }
    // calc results
    state
        .iter()
        .enumerate()
        .filter_map(|(i, ch)| {
            if *ch == '#' {
                Some(i as isize + offset)
            } else {
                None
            }
        })
        .sum::<isize>()
}

fn part1(pots: &Pots) -> Result<isize> {
    Ok(calculate(pots, 20))
}

fn part2(pots: &Pots) -> Result<isize> {
    Ok(calculate(pots, 50000000000))
}

fn prefix_dots_count(chars: &Chars) -> isize {
    let mut sum = 0;
    for ch in chars {
        if *ch == '.' {
            sum += 1;
        } else {
            break;
        }
    }
    sum
}

fn suffix_dots_count(chars: &Chars, end: usize) -> isize {
    let mut sum = 0;
    for ch in chars[..end].iter().rev() {
        if *ch == '.' {
            sum += 1;
        } else {
            break;
        }
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example1() -> Result<()> {
        let input = [
            "initial state: #..#.#..##......###...###",
            "",
            "...## => #",
            "..#.. => #",
            ".#... => #",
            ".#.#. => #",
            ".#.## => #",
            ".##.. => #",
            ".#### => #",
            "#.#.# => #",
            "#.### => #",
            "##.#. => #",
            "##.## => #",
            "###.. => #",
            "###.# => #",
            "####. => #",
        ];
        let pots = parse(&input.join("\n"))?;
        assert_eq!(part1(&pots)?, 325);
        Ok(())
    }

    #[test]
    fn dots_prefix_count() {
        let cases = [
            ("#..#.#..##......###...###", 0),
            ("..#.#..##......###...###", 2),
            ("......###...###", 6),
            ("......", 6),
            ("", 0),
            ("##", 0),
            (".#", 1),
        ];
        for (val, exp) in cases {
            let case = val.chars().collect::<Chars>();
            assert_eq!(prefix_dots_count(&case), exp);
        }
    }

    #[test]
    fn dots_suffix_count() {
        let cases = [
            ("#..#.#..##......###...", usize::MAX, 3),
            ("#..#.#..##......###...", 16, 6),
            ("...", usize::MAX, 3),
            ("......###..####....", usize::MAX, 4),
            ("......", usize::MAX, 6),
            ("", usize::MAX, 0),
            ("##", usize::MAX, 0),
            ("#.", usize::MAX, 1),
        ];
        for (val, end, exp) in cases {
            let case = val.chars().collect::<Chars>();
            let end = if end == usize::MAX { case.len() } else { end };
            assert_eq!(suffix_dots_count(&case, end), exp);
        }
    }
}

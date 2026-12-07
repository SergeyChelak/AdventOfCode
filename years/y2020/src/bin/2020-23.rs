use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 23: Crab Cups", parse, part1, part2)
}

type Int = usize;
type Cups = Vec<Int>;

fn parse(input: &str) -> Result<Cups> {
    let cups = input
        .trim()
        .chars()
        .map(|x| {
            x.to_digit(10)
                .map(|x| x as Int)
                .ok_or_else(|| format!("input shouldn't contain non digit characters: `{x}`"))
        })
        .collect::<std::result::Result<Cups, _>>()?;

    let mut labels = cups.clone();
    labels.sort_unstable();
    if !labels.into_iter().eq(1..=cups.len()) {
        return Err("the cups must have every label from 1 to their number once".into());
    }
    // the current cup, the three picked up and the destination
    if cups.len() < 5 {
        return Err("a move needs at least 5 cups".into());
    }
    Ok(cups)
}

fn part1(cups: &Cups) -> Result<String> {
    let result = simulate(cups, 100);
    let mut output = String::new();
    let mut idx = 1;
    (0..cups.len() - 1).for_each(|_| {
        output.push_str(&result[idx].to_string());
        idx = result[idx];
    });
    Ok(output)
}

fn part2(cups: &Cups) -> Result<Int> {
    let mut cups = cups.clone();
    let max = *cups.iter().max().expect("Cups can't be empty");
    for x in max + 1..=1000000 {
        cups.push(x);
    }
    let result = simulate(&cups, 10000000);
    let one = result[1];
    let two = result[one];
    Ok(one * two)
}

fn simulate(cups: &Cups, steps: usize) -> Cups {
    let mut next = vec![0; cups.len() + 1];
    for i in 0..cups.len() - 1 {
        next[cups[i]] = cups[i + 1];
    }
    next[cups[cups.len() - 1]] = cups[0];

    let mut current = cups[0];
    for _ in 0..steps {
        let mut pickup = Vec::new();
        let mut tmp = current;
        for _ in 0..3 {
            tmp = next[tmp];
            pickup.push(tmp);
        }

        let mut new;
        let mut i = 1;
        loop {
            new = if current > i {
                current - i
            } else {
                cups.len() + current - i
            };
            if !pickup.contains(&new) {
                break;
            }
            i += 1;
        }

        next.swap(new, current);
        next.swap(current, pickup[pickup.len() - 1]);

        current = next[current];
    }
    next
}

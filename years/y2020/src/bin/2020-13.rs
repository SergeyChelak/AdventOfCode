use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 13: Shuttle Search", parse, part1, part2)
}

type Int = isize;

struct Element {
    id: Int,
    order: Int,
}

struct Notes {
    estimate: Int,
    elements: Vec<Element>,
}

fn parse(input: &str) -> Result<Notes> {
    let lines = input.lines().collect::<Vec<_>>();
    let [estimate, ids] = lines.as_slice() else {
        return Err("two lines are expected: the estimate and the bus ids".into());
    };
    let estimate = estimate
        .parse::<Int>()
        .map_err(|_| format!("estimate `{estimate}` is not an integer"))?;

    let elements = ids
        .split(',')
        .enumerate()
        .filter_map(|(order, s)| {
            let id = s.parse::<Int>().ok()?;
            Some(Element {
                id,
                order: order as Int,
            })
        })
        .collect::<Vec<_>>();
    if elements.iter().any(|elem| elem.id == 0) {
        return Err("bus id 0".into());
    }

    Ok(Notes { estimate, elements })
}

fn part1(notes: &Notes) -> Result<Int> {
    notes
        .elements
        .iter()
        .map(|elem| elem.id)
        .map(|id| (id, id - notes.estimate % id))
        .min_by_key(|a| a.1)
        .map(|(id, time)| id * time)
        .ok_or("no bus ids".into())
}

fn part2(notes: &Notes) -> Result<Int> {
    let pairs = notes
        .elements
        .iter()
        .map(|elem| (elem.id, elem.id - elem.order))
        .collect::<Vec<_>>();
    Ok(crt(&pairs))
}

fn egcd(a: Int, b: Int) -> (Int, Int, Int) {
    if a == 0 {
        (b, 0, 1)
    } else {
        let (g, x, y) = egcd(b % a, a);
        (g, y - (b / a) * x, x)
    }
}

fn mod_inv(x: Int, n: Int) -> Int {
    let (_, x, _) = egcd(x, n);
    (x % n + n) % n
}

fn crt(pairs: &[(Int, Int)]) -> Int {
    let product = pairs.iter().map(|(r, _)| r).product::<Int>();
    pairs.iter().fold(0, |acc, (i, j)| {
        let p = product / i;
        acc + j * mod_inv(p, *i) * p
    }) % product
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case1() -> Result<()> {
        let notes = parse(&["939", "7,13,x,x,59,x,31,19"].join("\n"))?;
        assert_eq!(part1(&notes)?, 295);
        Ok(())
    }

    #[test]
    fn case2() -> Result<()> {
        let samples = [
            ("17,x,13,19", 3417),
            ("67,7,59,61", 754018),
            ("67,x,7,59,61", 779210),
            ("67,7,x,59,61", 1261476),
            ("1789,37,47,1889", 1202161486),
        ];
        for (input, expected) in samples {
            let notes = parse(&["939", input].join("\n"))?;
            assert_eq!(part2(&notes)?, expected)
        }
        Ok(())
    }
}

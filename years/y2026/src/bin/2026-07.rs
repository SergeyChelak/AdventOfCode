use std::{collections::HashMap, str::FromStr};

use algo::{
    Point2d,
    linear::{Fraction, Solution, solve_exact, whole_numbers},
};
use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 7: Lava Flows", parse, part1, part2)
}

type Int = i64;
type Point = Point2d<Int>;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Instruction {
    Exact(Point),
    Relative { offset: Point, to: String },
    Between { a: String, b: String },
}

type InputElement = (String, Instruction);
type Input = Vec<InputElement>;

fn parse(input: &str) -> Result<Input> {
    input
        .lines()
        .map(parse_line)
        .collect::<Result<Vec<InputElement>>>()
}

fn parse_line(value: &str) -> Result<InputElement> {
    let tokens = value.split_whitespace().collect::<Vec<_>>();
    let name = tokens[0].to_string();

    if value.contains("at") {
        let point = Point::from_str(tokens[3])?;
        return Ok((name, Instruction::Exact(point)));
    }

    if value.contains("from") {
        let point = Point::from_str(tokens[2])?;
        let to = tokens[4].to_string();
        return Ok((name, Instruction::Relative { offset: point, to }));
    }

    if value.contains("between") && value.contains("and") {
        let a = tokens[3].to_string();
        let b = tokens[5].to_string();
        return Ok((name, Instruction::Between { a, b }));
    }

    Err(format!("Failed to parse {value}: unexpected format").into())
}

fn part1(input: &[InputElement]) -> Result<String> {
    let mut map = HashMap::<&str, Instruction>::new();
    input.iter().for_each(|(name, instr)| {
        map.insert(name.as_str(), instr.clone());
    });

    let Some(p) = eval(&mut map, "SHOVEL") else {
        return Err("Shovel not found".into());
    };

    Ok(format!("{},{}", p.x, p.y))
}

fn eval(map: &mut HashMap<&str, Instruction>, name: &str) -> Option<Point> {
    let instr = map.get(name)?.clone();
    match instr {
        Instruction::Exact(p) => Some(p),
        Instruction::Relative { offset, to } => {
            let relative = eval(map, to.as_str())?;
            let p = relative + offset;
            *map.get_mut(name)? = Instruction::Exact(p);
            Some(p)
        }
        Instruction::Between { a, b } => {
            let a = eval(map, a.as_str())?;
            let b = eval(map, b.as_str())?;
            let p = Point::new((a.x + b.x) / 2, (a.y + b.y) / 2);
            *map.get_mut(name)? = Instruction::Exact(p);
            Some(p)
        }
    }
}

fn part2(input: &[InputElement]) -> Result<String> {
    let equations = input
        .iter()
        .map(|(name, instr)| match instr {
            Instruction::Exact(p) => (vec![(name, 1)], *p),
            Instruction::Relative { offset, to } => (vec![(name, 1), (to, -1)], *offset),
            Instruction::Between { a, b } => (vec![(name, 2), (a, -1), (b, -1)], Point::zero()),
        })
        .collect::<Vec<_>>();

    let mut indices = HashMap::<&str, usize>::new();
    for (name, _) in equations.iter().flat_map(|(terms, _)| terms) {
        let next = indices.len();
        indices.entry(name.as_str()).or_insert(next);
    }

    let rows = equations
        .iter()
        .map(|(terms, _)| {
            let mut row = vec![0; indices.len()];
            for (name, coefficient) in terms {
                row[indices[name.as_str()]] += coefficient;
            }
            row
        })
        .collect::<Vec<_>>();

    let Some(&x) = indices.get("X") else {
        return Err("X not found".into());
    };

    let coordinate = |axis: fn(&Point) -> Int| -> Result<Fraction> {
        let system = rows
            .iter()
            .zip(&equations)
            .map(|(row, (_, value))| (row, axis(value)))
            .collect::<Vec<_>>();

        match solve_exact(&system)? {
            Solution::None => Err("Instructions contradict each other".into()),
            Solution::Unique(values) => Ok(values[x]),
            Solution::Family(family) => {
                let free = vec![Fraction::from_integer(0); family.free().len()];
                Ok(family.at(&free)?[x])
            }
        }
    };

    let coordinates = [coordinate(|p| p.x)?, coordinate(|p| p.y)?];
    let Some(whole) = whole_numbers(&coordinates)? else {
        return Err("X is not at whole coordinates".into());
    };

    Ok(format!("{},{}", whole[0], whole[1]))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT: &str = "A is at 10606,13707
    B is +17,-161 from A
    C is -91,+60 from D
    E is at 10379,13888
    G is +0,-0 from H
    SHOVEL is between F and C
    F is at 9960,13817
    D is between E and B";

    #[test]
    fn parse_example_input() {
        let input = parse(EXAMPLE_INPUT).unwrap();
        assert_eq!(8, input.len());
    }

    #[test]
    fn part2_finds_x_through_points_that_stay_unknown() {
        let input = parse(
            "M is at 10,20
            M is between P and Q
            N is between P and Q
            X is +1,+2 from N",
        )
        .unwrap();
        assert_eq!("11,22", part2(&input).unwrap());
    }

    #[test]
    fn parse_one_line_different_cases() {
        assert_eq!(
            (
                "A".to_string(),
                Instruction::Exact(Point::new(10606, 13707))
            ),
            parse_line("A is at 10606,13707").unwrap()
        );

        assert_eq!(
            (
                "B".to_string(),
                Instruction::Relative {
                    offset: Point::new(17, -161),
                    to: "A".to_string()
                }
            ),
            parse_line("B is +17,-161 from A").unwrap()
        );

        assert_eq!(
            (
                "SHOVEL".to_string(),
                Instruction::Between {
                    a: "F".to_string(),
                    b: "C".to_string()
                }
            ),
            parse_line("SHOVEL is between F and C").unwrap()
        );
    }
}

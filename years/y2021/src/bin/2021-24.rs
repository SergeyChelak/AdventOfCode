use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 24: Arithmetic Logic Unit", parse, part1, part2)
}

type Int = isize;

#[derive(Debug, Clone)]
struct Parameters {
    div_z: Int,
    add_x: Int,
    add_y: Int,
}

#[derive(Debug, Clone, Copy)]
struct Equation {
    index: usize,
    value: Int,
}

type Equations = [Option<Equation>; 14];

fn make_equations(params: &[Parameters]) -> Result<Equations> {
    let mut result = [None; 14];
    let mut stack = Vec::new();
    for (i, p) in params.iter().enumerate() {
        if p.div_z == 1 {
            stack.push((i, p.clone()));
            continue;
        }
        if p.div_z == 26 {
            let (j, dep) = stack
                .pop()
                .ok_or("a block dividing z by 26 has no earlier block to pair with")?;
            let equation = Equation {
                index: j,
                value: p.add_x + dep.add_y,
            };
            result[i] = Some(equation);
            continue;
        }
        return Err(format!("z is divided by {} instead of 1 or 26", p.div_z).into());
    }
    Ok(result)
}

fn find_number(range: &[Int], equations: &Equations) -> Result<Int> {
    let mut numbers: [Option<Int>; 14] = [None; 14];

    while let Some((index, _)) = numbers
        .iter()
        .enumerate()
        .find(|(i, x)| equations[*i].is_none() && x.is_none())
    {
        'range: for var in range {
            for (dep_index, eq) in equations.iter().enumerate() {
                let Some(eq) = eq else {
                    continue;
                };
                if eq.index != index {
                    continue;
                }
                let dep = *var + eq.value;
                if !(1..=9).contains(&dep) {
                    continue;
                }
                numbers[index] = Some(*var);
                numbers[dep_index] = Some(dep);
                break 'range;
            }
        }
        if numbers[index].is_none() {
            return Err(
                format!("no digit is valid at position {index} of the model number").into(),
            );
        }
    }

    let number = numbers
        .iter()
        .inspect(|x| assert!(x.is_some()))
        .filter_map(|x| *x)
        .fold(0, |acc, x| acc * 10 + x);
    Ok(number)
}

fn parse(input: &str) -> Result<Vec<Parameters>> {
    let lines = input.lines().collect::<Vec<_>>();
    // a block of 18 instructions checks one of the 14 digits of a model number
    if lines.len() != 14 * 18 {
        return Err("the program must have 14 blocks of 18 instructions".into());
    }

    let last_number = |s: &str| -> Result<Int> {
        s.split_whitespace()
            .last()
            .and_then(|x| x.parse::<Int>().ok())
            .ok_or_else(|| format!("invalid instruction `{s}`").into())
    };

    lines
        .chunks(18)
        .map(|chunk| {
            Ok(Parameters {
                div_z: last_number(chunk[4])?,
                add_x: last_number(chunk[5])?,
                add_y: last_number(chunk[15])?,
            })
        })
        .collect()
}

fn model_number(params: &[Parameters], range: &[Int]) -> Result<Int> {
    let equations = make_equations(params)?;
    find_number(range, &equations)
}

fn part1(params: &[Parameters]) -> Result<Int> {
    model_number(params, &(1..=9).rev().collect::<Vec<_>>())
}

fn part2(params: &[Parameters]) -> Result<Int> {
    model_number(params, &(1..=9).collect::<Vec<_>>())
}

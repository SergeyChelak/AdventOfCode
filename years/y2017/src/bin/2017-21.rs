use launcher::{ExitCode, Result};

use std::collections::HashMap;

fn main() -> ExitCode {
    launcher::run("Day 21: Fractal Art", parse, part1, part2)
}

type Value = char;
type Matrix = Vec<Vec<Value>>;
type Rules = HashMap<String, String>;

fn matrix_from_str(s: &str) -> Matrix {
    s.split('/')
        .map(|x| x.chars().collect::<Vec<Value>>())
        .collect::<Matrix>()
}

fn matrix_to_string(matrix: &Matrix) -> String {
    matrix
        .iter()
        .map(|arr| arr.iter().collect::<String>())
        .collect::<Vec<String>>()
        .join("/")
}

fn flip_horizontal(matrix: &Matrix) -> Matrix {
    let mut matrix = matrix.clone();
    matrix.iter_mut().for_each(|row| row.reverse());
    matrix
}

fn flip_vertical(matrix: &Matrix) -> Matrix {
    matrix.clone().into_iter().rev().collect::<Matrix>()
}

#[allow(clippy::needless_range_loop)]
fn transpose(matrix: &Matrix) -> Matrix {
    let n = matrix.len();
    let m = matrix[0].len();
    let mut result = vec![vec!['\0'; n]; m];
    for i in 0..n {
        for j in 0..m {
            result[j][i] = matrix[i][j];
        }
    }
    result
}

fn lighting_pixels(matrix: &Matrix) -> usize {
    matrix
        .iter()
        .map(|x| {
            x.iter()
                .map(|v| if *v == '#' { 1 } else { 0 })
                .sum::<usize>()
        })
        .sum::<usize>()
}

enum Operation {
    Nothing,
    Transpose,
    FlipVertical,
    FlipHorizontal,
}

fn parse(input: &str) -> Result<Rules> {
    let mut rules = HashMap::new();
    for line in input.lines() {
        let (inp, out) = line
            .split_once(" => ")
            .ok_or_else(|| format!("invalid pattern format `{line}`"))?;
        // a pattern is enhanced to a square one pixel bigger
        let dim = inp.split('/').count() + 1;
        let enhanced = matrix_from_str(out);
        if enhanced.len() != dim || enhanced.iter().any(|row| row.len() != dim) {
            return Err(format!("invalid size of the output in `{line}`").into());
        }
        rules.insert(inp.to_string(), out.to_string());
    }
    Ok(rules)
}

fn enhance_step(rules: &Rules, matrix: &mut Matrix) -> Result<()> {
    let len = matrix.len();
    let step = if len.is_multiple_of(2) {
        2
    } else if len.is_multiple_of(3) {
        3
    } else {
        panic!("Unexpected step size")
    };

    let mut output = {
        let dim = len / step * (step + 1);
        vec![vec!['\0'; dim]; dim]
    };
    for r in (0..len).step_by(step) {
        for c in (0..len).step_by(step) {
            let mut inner = vec![vec!['\0'; step]; step];
            for i in 0..step {
                for j in 0..step {
                    inner[i][j] = matrix[i + r][j + c];
                }
            }
            let pattern = find_pattern(rules, &mut inner).ok_or("matching pattern not found")?;
            let enhanced = &mut matrix_from_str(&pattern);
            let dim = 1 + step;
            let rx = (r / step) * dim;
            let cx = (c / step) * dim;
            for i in 0..dim {
                for j in 0..dim {
                    output[rx + i][cx + j] = enhanced[i][j];
                }
            }
        }
    }
    *matrix = output;
    Ok(())
}

fn find_pattern(rules: &Rules, matrix: &mut Matrix) -> Option<String> {
    let ops = [
        Operation::Nothing,
        Operation::FlipHorizontal,
        Operation::FlipVertical,
        Operation::FlipHorizontal,
        Operation::Transpose,
        Operation::FlipHorizontal,
        Operation::FlipVertical,
        Operation::FlipHorizontal,
    ];
    for op in &ops {
        match op {
            Operation::Nothing => {}
            Operation::Transpose => *matrix = transpose(matrix),
            Operation::FlipHorizontal => *matrix = flip_horizontal(matrix),
            Operation::FlipVertical => *matrix = flip_vertical(matrix),
        }
        let key = matrix_to_string(matrix);
        if let Some(pattern) = rules.get(&key) {
            return Some(pattern.to_string());
        }
    }
    None
}

fn count_pixels(rules: &Rules, steps: usize) -> Result<usize> {
    let mut matrix = matrix_from_str(".#./..#/###");
    (0..steps).try_for_each(|_| enhance_step(rules, &mut matrix))?;
    Ok(lighting_pixels(&matrix))
}

fn part1(rules: &Rules) -> Result<usize> {
    count_pixels(rules, 5)
}

fn part2(rules: &Rules) -> Result<usize> {
    count_pixels(rules, 18)
}

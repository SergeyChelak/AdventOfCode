use algo::{Direction, Point2d, bounds};
use launcher::{Context, ExitCode, NoAnswer, Result};
use y2019::intcode_computer::{ExecutionStatus, Int, IntcodeComputer, Memory, parse_program};

use std::collections::HashMap;

fn main() -> ExitCode {
    launcher::run("Day 11: Space Police", parse, part1, part2)
}

type Position = Point2d<i32>;

const COLOR_BLACK: Int = 0;
const COLOR_WHITE: Int = 1;

fn parse(input: &str) -> Result<Memory> {
    Ok(parse_program(input))
}

fn paint(program: &[Int], initial_color: Option<Int>) -> Result<HashMap<Position, Int>> {
    let mut computer = IntcodeComputer::with_size(10 * 1024);
    computer.load_program(program);

    let mut panels: HashMap<Position, Int> = HashMap::new();
    let mut position = Position::zero();
    if let Some(color) = initial_color {
        panels.insert(position, color);
    }
    let mut direction = Direction::Up;
    loop {
        let inp = panels.get(&position).unwrap_or(&COLOR_BLACK);
        computer.push_input(*inp);
        let status = computer.run();
        if !matches!(status, ExecutionStatus::WaitForInput) {
            break;
        }
        let movement = computer.pop_output().ok_or("bad output for movement")?;
        let color = computer.pop_output().ok_or("bad output for color")?;
        panels.insert(position, color);
        direction = match movement {
            0 => direction.turn_left(),
            1 => direction.turn_right(),
            _ => return Err(format!("unexpected movement value {movement}").into()),
        };
        position = position.moved_by(&direction);
    }
    Ok(panels)
}

fn part1(program: &[Int]) -> Result<usize> {
    let panels = paint(program, None)?;
    Ok(panels.len())
}

fn part2(program: &[Int], ctx: &mut Context) -> Result<NoAnswer> {
    let panels = paint(program, Some(COLOR_WHITE))?;
    let values = panels.keys().copied().collect::<Vec<_>>();
    let bounds = bounds(&values).ok_or("failed to calculate bounds")?;

    let mut rows = Vec::new();
    for y in bounds.low.y..=bounds.high.y {
        let mut row = String::new();
        for x in bounds.low.x..=bounds.high.x {
            let p = Position::new(x, y);
            let color = panels.get(&p).unwrap_or(&COLOR_BLACK);
            let ch = if *color == 0 { ' ' } else { '#' };
            row.push(ch);
        }
        rows.push(row);
    }
    ctx.show(rows.join("\n"));
    Ok(NoAnswer)
}

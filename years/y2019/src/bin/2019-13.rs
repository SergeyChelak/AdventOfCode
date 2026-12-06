use algo::Point2d;
use launcher::{Context, ExitCode, Result};
use y2019::intcode_computer::{ExecutionStatus, Int, IntcodeComputer, Memory, parse_program};

use std::collections::HashMap;

fn main() -> ExitCode {
    launcher::run("Day 13: Care Package", parse, part1, part2)
}

const TILE_EMPTY: Int = 0;
const TILE_WALL: Int = 1;
const TILE_BLOCK: Int = 2;
const TILE_PADDLE: Int = 3;
const TILE_BALL: Int = 4;

const IS_ANIMATION_ENABLED: bool = false;

type Pixel = Point2d<Int>;

fn parse(input: &str) -> Result<Memory> {
    Ok(parse_program(input))
}

fn part1(program: &[Int]) -> Result<usize> {
    let mut computer = IntcodeComputer::with_size(2 * program.len());
    computer.load_program(program);
    let status = computer.run();
    if !matches!(status, ExecutionStatus::Halted) {
        return Err(format!("unexpected execution status: {status:?}").into());
    }
    let display = build_display(&computer)?;
    Ok(blocks_amount(&display))
}

fn part2(program: &[Int], ctx: &mut Context) -> Result<Int> {
    let mut memory = program.to_vec();
    // set 2 to play for free
    memory[0] = 2;
    let mut computer = IntcodeComputer::with_size(2 * memory.len());
    computer.load_program(&memory);
    loop {
        let status = computer.run();
        if matches!(status, ExecutionStatus::WrongInstruction { .. }) {
            return Err(format!("unexpected execution status: {status:?}").into());
        }
        let display = build_display(&computer)?;

        if IS_ANIMATION_ENABLED {
            let image = display_image(&display)?;
            ctx.show(format!("{image}\n"));
        }

        let blocks = blocks_amount(&display);
        if blocks == 0 {
            let score = display
                .get(&Pixel::new(-1, 0))
                .ok_or("score value must be stored")?;
            break Ok(*score);
        }
        if matches!(status, ExecutionStatus::WaitForInput) {
            let (ball, paddle) = sprites_position(&display);
            let command = match (ball.x, paddle.x) {
                (b, p) if b > p => 1,
                (b, p) if b < p => -1,
                _ => 0,
            };
            computer.push_input(command);
        }
    }
}

type PixelDisplay = HashMap<Pixel, Int>;

fn build_display(computer: &IntcodeComputer) -> Result<PixelDisplay> {
    let mut display = HashMap::new();
    for chunk in computer.outputs().chunks(3) {
        let &[x, y, tile] = chunk else {
            return Err("output is not a sequence of x, y and tile".into());
        };
        let point = Pixel::new(x, y);
        display.insert(point, tile);
    }
    Ok(display)
}

fn display_image(display: &PixelDisplay) -> Result<String> {
    let max_x = display.keys().map(|p| p.x).max().unwrap_or_default();
    let max_y = display.keys().map(|p| p.y).max().unwrap_or_default();
    let mut result = String::new();
    for y in 0..=max_y {
        for x in 0..=max_x {
            let pixel = Pixel::new(x, y);
            let value = display.get(&pixel).unwrap_or(&TILE_EMPTY);
            let ch = match *value {
                TILE_EMPTY => ' ',
                TILE_WALL => '#',
                TILE_BLOCK => 'X',
                TILE_PADDLE => '=',
                TILE_BALL => 'O',
                _ => return Err(format!("unexpected display value {value}").into()),
            };
            result.push(ch);
        }
        result.push('\n');
    }
    Ok(result)
}

fn blocks_amount(display: &PixelDisplay) -> usize {
    display.iter().filter(|(_, v)| **v == TILE_BLOCK).count()
}

fn sprites_position(display: &PixelDisplay) -> (Pixel, Pixel) {
    let mut ball = Pixel::zero();
    let mut paddle = Pixel::zero();
    display
        .iter()
        .filter(|(_, v)| **v == TILE_PADDLE || **v == TILE_BALL)
        .for_each(|(p, v)| {
            if *v == TILE_BALL {
                ball = *p;
            }
            if *v == TILE_PADDLE {
                paddle = *p;
            }
        });
    (ball, paddle)
}

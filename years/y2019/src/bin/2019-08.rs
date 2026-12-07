use launcher::{Context, ExitCode, NoAnswer, Result};

fn main() -> ExitCode {
    launcher::run("Day 8: Space Image Format", parse, part1, part2)
}

const LAYER_WIDTH: usize = 25;
const LAYER_HEIGHT: usize = 6;
const LAYER_SIZE: usize = LAYER_HEIGHT * LAYER_WIDTH;

// const COLOR_BLACK: char = '0';
const COLOR_WHITE: char = '1';
const COLOR_TRANSPARENT: char = '2';

fn parse(input: &str) -> Result<Vec<char>> {
    let pixels = input.trim().chars().collect::<Vec<_>>();
    if let Some(ch) = pixels.iter().find(|ch| !ch.is_ascii_digit()) {
        return Err(format!("non-digit value `{ch}` found").into());
    }
    Ok(pixels)
}

fn part1(pixels: &[char]) -> Result<usize> {
    let mut zeros = usize::MAX;
    let mut value = 0usize;
    for arr in pixels.chunks(LAYER_SIZE) {
        let mut usage = [0usize; 10];
        arr.iter()
            .map(|ch| ch.to_digit(10).expect("Non-digit value found"))
            .for_each(|digit| usage[digit as usize] += 1);
        if usage[0] < zeros {
            value = usage[1] * usage[2];
            zeros = usage[0];
        }
    }
    Ok(value)
}

fn part2(pixels: &[char], ctx: &mut Context) -> Result<NoAnswer> {
    let mut output = [COLOR_TRANSPARENT; LAYER_SIZE];

    for arr in pixels.chunks(LAYER_SIZE) {
        for (i, ch) in arr.iter().enumerate() {
            if output[i] != COLOR_TRANSPARENT {
                continue;
            }
            output[i] = *ch;
        }
    }

    let mut picture = String::new();
    for (i, ch) in output.iter().enumerate() {
        if i % LAYER_WIDTH == 0 && i > 0 {
            picture.push('\n')
        }
        let val = match *ch {
            COLOR_WHITE => '*',
            _ => ' ',
        };
        picture.push(val);
    }
    ctx.show(picture);

    Ok(NoAnswer)
}

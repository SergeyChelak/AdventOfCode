use launcher::{Context, ExitCode, NoAnswer, Result};

fn main() -> ExitCode {
    launcher::run("Day 8: Two-Factor Authentication", parse, part1, part2)
}

const DISPLAY_WIDE: usize = 50;
const DISPLAY_TALL: usize = 6;

enum Operation {
    Rect(usize, usize),
    RotateRow(usize, usize),
    RotateCol(usize, usize),
}

impl Operation {
    fn from_str(s: &str) -> Result<Self> {
        let (cmd, rest) = s
            .split_once(' ')
            .ok_or_else(|| format!("unknown operation `{s}`"))?;
        match cmd {
            "rect" => Self::rect_from(rest),
            "rotate" => Self::rotate_from(rest),
            _ => Err(format!("unexpected instruction `{cmd}`").into()),
        }
    }

    fn rect_from(s: &str) -> Result<Self> {
        let unknown = || format!("unknown rect `{s}`");
        let (wide, tall) = s.split_once('x').ok_or_else(unknown)?;
        let wide = wide.parse::<usize>().map_err(|_| unknown())?;
        let tall = tall.parse::<usize>().map_err(|_| unknown())?;
        Ok(Self::Rect(wide, tall))
    }

    fn rotate_from(s: &str) -> Result<Self> {
        let unknown = || format!("unknown rotation `{s}`");
        let (dir, rest) = s.split_once('=').ok_or_else(unknown)?;
        let is_row = dir.starts_with("row");
        let (number, count) = rest.split_once(" by ").ok_or_else(unknown)?;
        let number = number.parse::<usize>().map_err(|_| unknown())?;
        let count = count.parse::<usize>().map_err(|_| unknown())?;
        if is_row {
            Ok(Self::RotateRow(number, count))
        } else {
            Ok(Self::RotateCol(number, count))
        }
    }

    /// Whether the operation stays inside a display of the given size.
    fn fits(&self, wide: usize, tall: usize) -> bool {
        match self {
            Operation::Rect(w, t) => *w <= wide && *t <= tall,
            Operation::RotateCol(x, _) => *x < wide,
            Operation::RotateRow(y, _) => *y < tall,
        }
    }
}

struct Display {
    pixels: Vec<Vec<bool>>,
}

impl Display {
    fn new(wide: usize, tall: usize) -> Self {
        Self {
            pixels: vec![vec![false; wide]; tall],
        }
    }

    fn execute(&mut self, op: &Operation) {
        match op {
            Operation::Rect(wide, tall) => self.execute_rect(*wide, *tall),
            Operation::RotateCol(x, count) => self.execute_rotate_col(*x, *count),
            Operation::RotateRow(y, count) => self.execute_rotate_row(*y, *count),
        }
    }

    #[allow(clippy::needless_range_loop)]
    fn execute_rect(&mut self, wide: usize, tall: usize) {
        for r in 0..tall {
            for c in 0..wide {
                self.pixels[r][c] = true;
            }
        }
    }

    #[allow(clippy::needless_range_loop)]
    fn execute_rotate_col(&mut self, x: usize, count: usize) {
        let mut arr = Vec::new();
        for r in 0..self.pixels.len() {
            arr.push(self.pixels[r][x]);
        }
        let len = arr.len();
        let mut rotated = vec![false; len];
        for i in 0..len {
            rotated[(i + count) % len] = arr[i];
        }
        for r in 0..self.pixels.len() {
            self.pixels[r][x] = rotated[r];
        }
    }

    fn execute_rotate_row(&mut self, y: usize, count: usize) {
        let row = &self.pixels[y];
        let len = row.len();

        let mut rotated = vec![false; len];
        for i in 0..len {
            rotated[(i + count) % len] = row[i];
        }

        self.pixels[y] = rotated;
    }

    fn lit_pixels_count(&self) -> usize {
        self.pixels
            .iter()
            .map(|row| row.iter().filter(|&px| *px).count())
            .sum()
    }

    fn picture(&self) -> String {
        let rows = self.pixels.iter().map(|row| {
            row.iter()
                .map(|px| if *px { '#' } else { ' ' })
                .collect::<String>()
        });
        rows.collect::<Vec<_>>().join("\n")
    }
}

fn parse(input: &str) -> Result<Vec<Operation>> {
    input
        .lines()
        .map(|s| {
            let op = Operation::from_str(s)?;
            if !op.fits(DISPLAY_WIDE, DISPLAY_TALL) {
                return Err(format!("`{s}` is outside of the display").into());
            }
            Ok(op)
        })
        .collect()
}

fn part1(operations: &[Operation]) -> Result<usize> {
    Ok(execute_all(operations).lit_pixels_count())
}

fn part2(operations: &[Operation], ctx: &mut Context) -> Result<NoAnswer> {
    ctx.show(execute_all(operations).picture());
    Ok(NoAnswer)
}

fn execute_all(operations: &[Operation]) -> Display {
    let mut display = Display::new(DISPLAY_WIDE, DISPLAY_TALL);
    operations.iter().for_each(|op| {
        display.execute(op);
    });
    display
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn operations() {
        let mut display = Display::new(7, 3);
        {
            display.execute(&Operation::Rect(3, 2));
            let pixels = convert(&["###....", "###....", "......."]);
            assert!(is_equal(&pixels, &display.pixels));
        }
        {
            // rotate column x=1 by 1
            display.execute(&Operation::RotateCol(1, 1));
            let pixels = convert(&["#.#....", "###....", ".#....."]);
            assert!(is_equal(&pixels, &display.pixels));
        }
        {
            // rotate row y=0 by 4
            display.execute(&Operation::RotateRow(0, 4));
            let pixels = convert(&["....#.#", "###....", ".#....."]);
            assert!(is_equal(&pixels, &display.pixels));
        }
        {
            // rotate column x=1 by 1
            display.execute(&Operation::RotateCol(1, 1));
            let pixels = convert(&[".#..#.#", "#.#....", ".#....."]);
            assert!(is_equal(&pixels, &display.pixels));
        }
    }

    fn is_equal(a: &[Vec<bool>], b: &[Vec<bool>]) -> bool {
        if a.len() != b.len() {
            return false;
        }
        for i in 0..a.len() {
            if a[i].len() != b[i].len() {
                return false;
            }
            for j in 0..a[i].len() {
                if a[i][j] != b[i][j] {
                    return false;
                }
            }
        }
        true
    }

    fn convert(inp: &[&str]) -> Vec<Vec<bool>> {
        let mut result = vec![];
        for i in 0..inp.len() {
            result.push(vec![]);
            for ch in inp[i].chars() {
                result[i].push(ch == '#');
            }
        }
        result
    }
}

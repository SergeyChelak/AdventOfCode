use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 11: Cosmic Expansion", parse, part1, part2)
}

type Int = usize;
type Location = (Int, Int);

struct Image {
    locations: Vec<Location>,
    is_empty_row: Vec<bool>,
    is_empty_col: Vec<bool>,
}

fn parse(input: &str) -> Result<Image> {
    let lines = input.lines().collect::<Vec<_>>();
    let rows = lines.len();
    let cols = lines.first().ok_or("empty image")?.len();
    if lines.iter().any(|line| line.len() != cols) {
        return Err("lines of different length".into());
    }
    let mut is_empty_row = vec![true; rows];
    let mut is_empty_col = vec![true; cols];
    let mut locations: Vec<Location> = Vec::new();
    for (row, line) in lines.iter().enumerate() {
        let size_before = locations.len();
        for (col, ch) in line.chars().enumerate() {
            if ch == '#' {
                locations.push((row as Int, col as Int));
                is_empty_col[col] = false;
            }
        }
        if locations.len() > size_before {
            is_empty_row[row] = false;
        }
    }
    if locations.is_empty() {
        return Err("no galaxies in the image".into());
    }
    Ok(Image {
        locations,
        is_empty_row,
        is_empty_col,
    })
}

fn calculate(image: &Image, sparse: usize) -> usize {
    // expand galaxy
    let mut locations = image.locations.clone();
    for (row, _) in image
        .is_empty_row
        .iter()
        .enumerate()
        .filter(|(_, val)| **val)
        .rev()
    {
        locations
            .iter_mut()
            .filter(|elem| elem.0 > row)
            .for_each(|elem| elem.0 += sparse);
    }

    for (col, _) in image
        .is_empty_col
        .iter()
        .enumerate()
        .filter(|(_, val)| **val)
        .rev()
    {
        locations
            .iter_mut()
            .filter(|elem| elem.1 > col)
            .for_each(|elem| elem.1 += sparse);
    }

    let mut sum = 0;
    let count = locations.len();
    for from in 0..count - 1 {
        for to in from + 1..count {
            let (row_a, col_a) = locations[from];
            let (row_b, col_b) = locations[to];
            sum += row_a.abs_diff(row_b) + col_a.abs_diff(col_b);
        }
    }
    sum
}

fn part1(image: &Image) -> Result<usize> {
    Ok(calculate(image, 1))
}

fn part2(image: &Image) -> Result<usize> {
    Ok(calculate(image, 1000000 - 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex1() -> Result<()> {
        assert_eq!(part1(&puzzle_example()?)?, 374);
        Ok(())
    }

    #[test]
    fn ex2() -> Result<()> {
        assert_eq!(calculate(&puzzle_example()?, 10 - 1), 1030);
        assert_eq!(calculate(&puzzle_example()?, 100 - 1), 8410);
        Ok(())
    }

    fn puzzle_example() -> Result<Image> {
        let lines = [
            "...#......",
            ".......#..",
            "#.........",
            "..........",
            "......#...",
            ".#........",
            ".........#",
            "..........",
            ".......#..",
            "#...#.....",
        ];
        parse(&lines.join("\n"))
    }
}

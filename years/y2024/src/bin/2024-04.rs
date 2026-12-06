use algo::{Direction8, Grid, Point2d};
use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 4: Ceres Search", parse, part1, part2)
}

type Point = Point2d<usize>;
type WordSearch = Grid<char, usize>;

fn parse(input: &str) -> Result<WordSearch> {
    Ok(input.parse()?)
}

fn part1(letters: &WordSearch) -> Result<usize> {
    let total = letters
        .iter()
        .filter(|(_, letter)| **letter == 'X')
        .map(|(start, _)| {
            Direction8::ALL
                .into_iter()
                .filter(|direction| {
                    let rest = letters.ray(start, *direction).map(|(_, letter)| *letter);
                    rest.take(3).eq("MAS".chars())
                })
                .count()
        })
        .sum();
    Ok(total)
}

fn part2(letters: &WordSearch) -> Result<usize> {
    let total = letters
        .iter()
        .filter(|(center, letter)| **letter == 'A' && is_x_pattern(letters, *center))
        .count();
    Ok(total)
}

fn is_x_pattern(letters: &WordSearch, center: Point) -> bool {
    let letter = |direction: Direction8| {
        let neighbor = letters.neighbor(center, direction);
        neighbor.map(|(_, letter)| *letter)
    };
    let check = |a: Option<char>, b: Option<char>| -> bool {
        matches!((a, b), (Some('M'), Some('S')) | (Some('S'), Some('M')))
    };
    check(letter(Direction8::UpLeft), letter(Direction8::DownRight))
        && check(letter(Direction8::UpRight), letter(Direction8::DownLeft))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_1() -> Result<()> {
        let letters = example()?;
        assert_eq!(part1(&letters)?, 18);
        Ok(())
    }

    #[test]
    fn case_2() -> Result<()> {
        let letters = example()?;
        assert_eq!(part2(&letters)?, 9);
        Ok(())
    }

    fn example() -> Result<WordSearch> {
        let input = [
            "MMMSXXMASM",
            "MSAMXMSMSA",
            "AMXSXMAAMM",
            "MSAMASMSMX",
            "XMASAMXAMM",
            "XXAMMXXAMA",
            "SMSMSASXSS",
            "SAXAMASAAA",
            "MAMMMXMMMM",
            "MXMXAXMASX",
        ];
        parse(&input.join("\n"))
    }
}

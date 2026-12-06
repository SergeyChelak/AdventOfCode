use launcher::{ExitCode, Result};
use y2017::knot_hash::KnotHashable;

fn main() -> ExitCode {
    launcher::run("Day 14: Disk Defragmentation", parse, part1, part2)
}

fn parse(input: &str) -> Result<String> {
    Ok(input.trim_end().to_string())
}

fn part1(key: &str) -> Result<u32> {
    let used = (0..128).fold(0, |acc, i| {
        acc + format!("{}-{i}", key)
            .knot_hash()
            .chars()
            .filter_map(|ch| ch.to_digit(16))
            .map(|x| {
                (0..4)
                    .map(|offset| x & (0x1 << offset))
                    .map(|val| if val == 0 { 0 } else { 1 })
                    .sum::<u32>()
            })
            .sum::<u32>()
    });
    Ok(used)
}

fn part2(key: &str) -> Result<usize> {
    let mut matrix = make_matrix(key);
    let mut regions = 0;
    for i in 0..matrix.len() {
        for j in 0..matrix[i].len() {
            if matrix[i][j] == 0 {
                continue;
            }
            fill_region(&mut matrix, i, j);
            regions += 1;
        }
    }
    Ok(regions)
}

type Matrix = Vec<Vec<i32>>;

fn make_matrix(input: &str) -> Matrix {
    (0..128)
        .map(|i| format!("{}-{i}", input))
        .map(|s| s.knot_hash())
        .map(|hash| hash2binary(&hash))
        .collect()
}

fn fill_region(matrix: &mut Matrix, row: usize, col: usize) {
    if matrix[row][col] == 0 {
        return;
    }
    matrix[row][col] = 0;
    if row > 0 {
        fill_region(matrix, row - 1, col);
    }
    if row < matrix.len() - 1 {
        fill_region(matrix, row + 1, col);
    }
    if col > 0 {
        fill_region(matrix, row, col - 1);
    }
    if col < matrix[row].len() - 1 {
        fill_region(matrix, row, col + 1);
    }
}

fn hash2binary(s: &str) -> Vec<i32> {
    let mut arr = Vec::new();
    s.chars().filter_map(|ch| ch.to_digit(16)).for_each(|x| {
        for offset in (0..4).rev() {
            let val = if x & (1 << offset) > 0 { 1 } else { 0 };
            arr.push(val);
        }
    });
    arr
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example1() -> Result<()> {
        assert_eq!(part1("flqrgnkx")?, 8108);
        Ok(())
    }

    #[test]
    fn example2() -> Result<()> {
        assert_eq!(part2("flqrgnkx")?, 1242);
        Ok(())
    }
}

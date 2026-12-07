use algo::{Direction, Grid, Point2d};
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
    let mut disk = make_disk(key)?;
    let mut regions = 0;
    for square in disk.points() {
        if disk[square] == 0 {
            continue;
        }
        fill_region(&mut disk, square);
        regions += 1;
    }
    Ok(regions)
}

type Point = Point2d<usize>;
type Disk = Grid<i32, usize>;

fn make_disk(input: &str) -> Result<Disk> {
    let rows = (0..128)
        .map(|i| format!("{}-{i}", input))
        .map(|s| s.knot_hash())
        .map(|hash| hash2binary(&hash));
    Ok(Grid::from_rows(rows)?)
}

fn fill_region(disk: &mut Disk, square: Point) {
    if disk[square] == 0 {
        return;
    }
    disk[square] = 0;
    for direction in Direction::ALL {
        if let Some((adjacent, _)) = disk.neighbor(square, direction) {
            fill_region(disk, adjacent);
        }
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

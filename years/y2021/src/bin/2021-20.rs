use algo::Point2d;
use launcher::{ExitCode, Result};

use std::collections::HashSet;

fn main() -> ExitCode {
    launcher::run("Day 20: Trench Map", parse, part1, part2)
}

type Int = isize;
type Point = Point2d<Int>;
type Image = HashSet<Point>;

const LIGHT_PIXEL: char = '#';

const ENHANCEMENT_SIZE: usize = 512;

struct TrenchMap {
    enhancement: Vec<u8>,
    image: Image,
}

fn parse(data: &str) -> Result<TrenchMap> {
    let (enhancement, pixels) = data
        .split_once("\n\n")
        .ok_or("no empty line between the enhancement algorithm and the image")?;
    let enhancement = enhancement
        .trim()
        .chars()
        .map(|ch| (ch == LIGHT_PIXEL) as u8)
        .collect::<Vec<_>>();
    // a pixel is looked up by the 9 bits of its square
    if enhancement.len() != ENHANCEMENT_SIZE {
        return Err(format!(
            "the enhancement algorithm has {} pixels instead of {ENHANCEMENT_SIZE}",
            enhancement.len()
        )
        .into());
    }

    let mut image = Image::new();
    for (row, line) in pixels.split('\n').enumerate() {
        for (col, ch) in line.chars().enumerate() {
            if ch != LIGHT_PIXEL {
                continue;
            }
            let point = Point::new(col as isize, row as isize);
            image.insert(point);
        }
    }
    Ok(TrenchMap { enhancement, image })
}

fn enhance(map: &TrenchMap, times: usize) -> Option<usize> {
    if !times.is_multiple_of(2) {
        return None;
    }
    let infinity_values = if map.enhancement[0] == 1 {
        [
            map.enhancement[map.enhancement.len() - 1] as usize,
            map.enhancement[0] as usize,
        ]
    } else {
        [0, 0]
    };

    let mut inf_idx = 0usize;

    let mut image: Option<Image> = Some(map.image.clone());
    for _ in 0..times {
        let prev = image?;
        let inf = infinity_values[inf_idx];
        image = enhance_image(&prev, &map.enhancement, inf);
        inf_idx = (inf_idx + 1) % 2;
    }

    Some(image?.len())
}

fn part1(map: &TrenchMap) -> Result<usize> {
    enhance(map, 2).ok_or("no light pixels in the image".into())
}

fn part2(map: &TrenchMap) -> Result<usize> {
    enhance(map, 50).ok_or("no light pixels in the image".into())
}

fn enhance_image(image: &Image, enhancement: &[u8], infinity: usize) -> Option<Image> {
    let (min_x, max_x) = bounds(image, &|p| p.x)?;
    let (min_y, max_y) = bounds(image, &|p| p.y)?;

    let mut result = Image::new();
    const OFFSET: Int = 1;
    for y in min_y - OFFSET..=max_y + OFFSET {
        for x in min_x - OFFSET..=max_x + OFFSET {
            let mut total = 0;
            for r in y - 1..=y + 1 {
                for c in x - 1..=x + 1 {
                    let val = if (min_x..=max_x).contains(&c) && (min_y..=max_y).contains(&r) {
                        let p = Point::new(c, r);
                        if image.contains(&p) { 1 } else { 0 }
                    } else {
                        infinity
                    };
                    total = (total << 1) | val;
                }
            }

            if enhancement[total] == 1 {
                let point = Point::new(x, y);
                result.insert(point);
            }
        }
    }

    Some(result)
}

fn bounds(image: &Image, criteria: &impl Fn(&Point) -> Int) -> Option<(Int, Int)> {
    let (Some(lower), Some(upper)) = (
        image.iter().map(criteria).min(),
        image.iter().map(criteria).max(),
    ) else {
        return None;
    };
    Some((lower, upper))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case1() -> Result<()> {
        assert_eq!(part1(&example()?)?, 35);
        Ok(())
    }

    #[test]
    fn case2() -> Result<()> {
        assert_eq!(part2(&example()?)?, 3351);
        Ok(())
    }

    fn example() -> Result<TrenchMap> {
        let data = "..#.#..#####.#.#.#.###.##.....###.##.#..###.####..#####..#....#..#..##..###..######.###...####..#..#####..##..#.#####...##.#.#..#.##..#.#......#.###.######.###.####...#.##.##..#..#..#####.....#.#....###..#.##......#.....#..#..#..##..#...##.######.####.####.#.#...#.......#..#.#.#...####.##.#......#..#...##.#.##..#...##.#.##..###.#......#.#.......#.#.#.####.###.##...#.....####.#..#..#.##.#....##..#.####....##...##..#...#......#.#.......#.......##..####..#...#.#.#...##..#.#..###..#####........#..####......#..#

        #..#.
        #....
        ##..#
        ..#..
        ..###
";
        parse(data)
    }
}

use algo::search::reachable;
use algo::{Grid, Point2d};
use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 21: Step Counter", parse, part1, part2)
}

type Position = Point2d<usize>;

enum MapElement {
    Plot,
    Rock,
}

type Map = Grid<MapElement, usize>;

struct Garden {
    map: Map,
    start: Position,
}

fn parse(input: &str) -> Result<Garden> {
    let tiles: Grid<char, usize> = input.parse()?;
    if tiles.is_empty() {
        return Err("empty map".into());
    }
    let start = tiles.position(|ch| *ch == 'S').unwrap_or(Position::zero());
    let map = tiles.map(|ch| match ch {
        '#' => MapElement::Rock,
        _ => MapElement::Plot,
    });
    Ok(Garden { map, start })
}

fn search(map: &Map, start: Position, max_steps: usize) -> usize {
    let adjacent_plots = |from: &Position| {
        let adjacent = map.neighbors(*from);
        let plots = adjacent.filter(|(_, element)| matches!(element, MapElement::Plot));
        plots.map(|(adj, _)| adj)
    };
    reachable([start], adjacent_plots)
        .take_while(|(_, steps)| *steps <= max_steps)
        .filter(|(_, steps)| steps % 2 == max_steps % 2)
        .count()
}

fn part1(garden: &Garden) -> Result<usize> {
    Ok(search(&garden.map, garden.start, 64))
}

fn part2(garden: &Garden) -> Result<usize> {
    let Garden { map, start } = garden;
    let steps = 26501365;
    let size = map.height();
    if size != map.width() {
        return Err("the map is not square".into());
    }
    if size < 2 {
        return Err("the map is too small".into());
    }
    if size / 2 != start.x || size / 2 != start.y {
        return Err("the start is not in the middle of the map".into());
    }
    if steps % size != size / 2 {
        return Err("the steps do not end at the edge of a map".into());
    }

    let grid_width = steps / size - 1;
    let odd = (grid_width / 2 * 2 + 1).pow(2);
    let even = (grid_width.div_ceil(2) * 2).pow(2);

    let odd_points = search(map, *start, size * 2 + 1);
    let even_points = search(map, *start, size * 2);

    let corner_t = search(map, Position::new(start.x, size - 1), size - 1);
    let corner_r = search(map, Position::new(0, start.y), size - 1);
    let corner_b = search(map, Position::new(start.x, 0), size - 1);
    let corner_l = search(map, Position::new(size - 1, start.y), size - 1);

    let small_tr = search(map, Position::new(0, size - 1), size / 2 - 1);
    let small_tl = search(map, Position::new(size - 1, size - 1), size / 2 - 1);
    let small_br = search(map, Position::zero(), size / 2 - 1);
    let small_bl = search(map, Position::new(size - 1, 0), size / 2 - 1);

    let large_tr = search(map, Position::new(0, size - 1), size * 3 / 2 - 1);
    let large_tl = search(map, Position::new(size - 1, size - 1), size * 3 / 2 - 1);
    let large_br = search(map, Position::zero(), size * 3 / 2 - 1);
    let large_bl = search(map, Position::new(size - 1, 0), size * 3 / 2 - 1);

    let result = odd * odd_points
        + even * even_points
        + corner_t
        + corner_r
        + corner_b
        + corner_l
        + (grid_width + 1) * (small_tr + small_tl + small_br + small_bl)
        + grid_width * (large_tr + large_tl + large_br + large_bl);
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex1() -> Result<()> {
        let lines = [
            "...........",
            ".....###.#.",
            ".###.##..#.",
            "..#.#...#..",
            "....#.#....",
            ".##..S####.",
            ".##..#...#.",
            ".......##..",
            ".##.#.####.",
            ".##..##.##.",
            "...........",
        ];
        let garden = parse(&lines.join("\n"))?;
        assert_eq!(search(&garden.map, garden.start, 6), 16);
        Ok(())
    }
}

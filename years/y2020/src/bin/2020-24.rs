use algo::Vec2;
use launcher::{ExitCode, Result};

use std::collections::{HashMap, HashSet};

fn main() -> ExitCode {
    launcher::run("Day 24: Lobby Layout", parse, part1, part2)
}

type TileMap = HashMap<HexagonalTile, bool>;

fn parse(input: &str) -> Result<Vec2<HexagonalDirection>> {
    input.lines().map(parse_directions).collect()
}

fn parse_directions(line: &str) -> Result<Vec<HexagonalDirection>> {
    let unknown = || format!("unknown direction in `{line}`");
    let mut result = Vec::new();
    let mut iter = line.chars().peekable();
    while iter.peek().is_some() {
        let ch1 = iter.next().expect("Can't be none");
        let mut ch2 = '\0';

        if ch1 == 's' || ch1 == 'n' {
            ch2 = iter.next().ok_or_else(unknown)?;
        }

        use HexagonalDirection::*;
        let val = match (ch1, ch2) {
            ('w', '\0') => West,
            ('e', '\0') => East,
            ('n', 'e') => NorthEast,
            ('n', 'w') => NorthWest,
            ('s', 'e') => SouthEast,
            ('s', 'w') => SouthWest,
            _ => return Err(unknown().into()),
        };
        result.push(val);
    }
    Ok(result)
}

fn make_tile_map(paths: &Vec2<HexagonalDirection>) -> TileMap {
    let mut tiles: HashMap<HexagonalTile, bool> = HashMap::new();
    for directions in paths.iter() {
        let tile = directions
            .iter()
            .fold(HexagonalTile::default(), |tile, dir| tile.moved_by(*dir));

        let entry = tiles.entry(tile).or_insert(false);
        *entry = !*entry;
    }
    tiles
}

fn part1(paths: &Vec2<HexagonalDirection>) -> Result<usize> {
    let map = make_tile_map(paths);
    Ok(black_tiles_count(&map))
}

fn part2(paths: &Vec2<HexagonalDirection>) -> Result<usize> {
    let mut map = make_tile_map(paths);
    for _ in 0..100 {
        map = simulate_day(&map);
    }
    Ok(black_tiles_count(&map))
}

fn simulate_day(map: &TileMap) -> TileMap {
    let mut candidates = HashSet::new();
    for (tile, is_black) in map.iter() {
        if !*is_black {
            continue;
        }
        candidates.insert(*tile);
        HexagonalDirection::all_cases()
            .iter()
            .map(|dir| tile.moved_by(*dir))
            .for_each(|adj| {
                candidates.insert(adj);
            });
    }

    let mut new_map = TileMap::new();
    let mut candidates = candidates.into_iter().collect::<Vec<_>>();
    while let Some(tile) = candidates.pop() {
        let black_adj = HexagonalDirection::all_cases()
            .iter()
            .map(|dir| tile.moved_by(*dir))
            .fold(0, |acc, adj| {
                let is_black = map.get(&adj).unwrap_or(&false);
                if *is_black { acc + 1 } else { acc }
            });
        let is_black = *map.get(&tile).unwrap_or(&false);
        match (is_black, black_adj) {
            (true, x) if x == 0 || x > 2 => {
                new_map.insert(tile, false);
            }
            (false, 2) => {
                new_map.insert(tile, true);
            }
            _ => {
                if is_black {
                    new_map.insert(tile, is_black);
                }
            }
        };
    }
    new_map
}

fn black_tiles_count(map: &TileMap) -> usize {
    map.values().filter(|x| **x).count()
}

type Int = isize;

#[derive(Debug, Clone, Copy)]
enum HexagonalDirection {
    East,
    West,
    NorthEast,
    NorthWest,
    SouthEast,
    SouthWest,
}

impl HexagonalDirection {
    fn all_cases() -> [HexagonalDirection; 6] {
        use HexagonalDirection::*;
        [East, West, NorthEast, NorthWest, SouthEast, SouthWest]
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
struct HexagonalTile {
    a: Int,
    r: Int,
    c: Int,
}

impl HexagonalTile {
    // https://en.wikipedia.org/wiki/Hexagonal_Efficient_Coordinate_System
    fn moved_by(&self, direction: HexagonalDirection) -> Self {
        match direction {
            HexagonalDirection::East => self.moved_east(),
            HexagonalDirection::West => self.moved_west(),
            HexagonalDirection::NorthEast => self.moved_north_east(),
            HexagonalDirection::NorthWest => self.moved_north_west(),
            HexagonalDirection::SouthEast => self.moved_south_east(),
            HexagonalDirection::SouthWest => self.moved_south_west(),
        }
    }

    fn moved_east(&self) -> Self {
        Self {
            a: self.a,
            r: self.r,
            c: self.c + 1,
        }
    }

    fn moved_west(&self) -> Self {
        Self {
            a: self.a,
            r: self.r,
            c: self.c - 1,
        }
    }

    fn moved_north_east(&self) -> Self {
        Self {
            a: 1 - self.a,
            r: self.r - (1 - self.a),
            c: self.c + self.a,
        }
    }

    fn moved_north_west(&self) -> Self {
        Self {
            a: 1 - self.a,
            r: self.r - (1 - self.a),
            c: self.c - (1 - self.a),
        }
    }

    fn moved_south_east(&self) -> Self {
        Self {
            a: 1 - self.a,
            r: self.r + self.a,
            c: self.c + self.a,
        }
    }

    fn moved_south_west(&self) -> Self {
        Self {
            a: 1 - self.a,
            r: self.r + self.a,
            c: self.c - (1 - self.a),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case1() -> Result<()> {
        assert_eq!(part1(&example()?)?, 10);
        Ok(())
    }

    #[test]
    fn case2() -> Result<()> {
        assert_eq!(part2(&example()?)?, 2208);
        Ok(())
    }

    fn example() -> Result<Vec2<HexagonalDirection>> {
        let lines = [
            "sesenwnenenewseeswwswswwnenewsewsw",
            "neeenesenwnwwswnenewnwwsewnenwseswesw",
            "seswneswswsenwwnwse",
            "nwnwneseeswswnenewneswwnewseswneseene",
            "swweswneswnenwsewnwneneseenw",
            "eesenwseswswnenwswnwnwsewwnwsene",
            "sewnenenenesenwsewnenwwwse",
            "wenwwweseeeweswwwnwwe",
            "wsweesenenewnwwnwsenewsenwwsesesenwne",
            "neeswseenwwswnwswswnw",
            "nenwswwsewswnenenewsenwsenwnesesenew",
            "enewnwewneswsewnwswenweswnenwsenwsw",
            "sweneswneswneneenwnewenewwneswswnese",
            "swwesenesewenwneswnwwneseswwne",
            "enesenwswwswneneswsenwnewswseenwsese",
            "wnwnesenesenenwwnenwsewesewsesesew",
            "nenewswnwewswnenesenwnesewesw",
            "eneswnwswnwsenenwnwnwwseeswneewsenese",
            "neswnwewnwnwseenwseesewsenwsweewe",
            "wseweeenwnesenwwwswnew",
        ];
        parse(&lines.join("\n"))
    }
}

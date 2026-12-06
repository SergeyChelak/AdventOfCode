use algo::{Grid, Point2d, search};
use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 22: Mode Maze", parse, part1, part2)
}

type UInt = usize;
type Coordinate = Point2d<UInt>;
type GeologicMap = Grid<UInt, UInt>;
type ErosionMap = Grid<RegionErosion, UInt>;

#[derive(Copy, Clone, Debug)]
enum RegionErosion {
    Rocky,
    Wet,
    Narrow,
}

struct Cave {
    depth: usize,
    target: Coordinate,
}

fn parse(input: &str) -> Result<Cave> {
    let lines = input.lines().collect::<Vec<_>>();
    let [depth, target] = lines.as_slice() else {
        return Err("a depth and a target are expected".into());
    };
    let depth = depth
        .strip_prefix("depth: ")
        .and_then(|value| value.parse::<usize>().ok())
        .ok_or_else(|| format!("unknown depth `{depth}`"))?;
    let target = target
        .strip_prefix("target: ")
        .and_then(|value| value.parse::<Coordinate>().ok())
        .ok_or_else(|| format!("unknown target `{target}`"))?;
    Ok(Cave { depth, target })
}

fn part1(cave: &Cave) -> Result<UInt> {
    let map = geologic_map(
        cave.target.y + 1,
        cave.target.x + 1,
        cave.depth,
        cave.target,
    )?;
    Ok(risk(&map, cave.depth))
}

fn part2(cave: &Cave) -> Result<usize> {
    let rate = 20;
    let geologic_map = geologic_map(
        1 + rate * cave.target.y,
        1 + rate * cave.target.x,
        cave.depth,
        cave.target,
    )?;
    let erosion_map = erosion_map(geologic_map, cave.depth);
    // dump(&erosion_map);
    // the way starts with the torch, which cannot be used in a wet region
    if matches!(erosion_map[Coordinate::zero()], RegionErosion::Wet) {
        return Err("the mouth of the cave is wet".into());
    }
    find(&erosion_map, cave.target).ok_or("the target is not reachable".into())
}

fn geologic_map(rows: usize, cols: usize, depth: UInt, target: Coordinate) -> Result<GeologicMap> {
    let mut regions = GeologicMap::filled(cols, rows, 0)?;
    for region in regions.points() {
        regions[region] = if region == Coordinate::zero() || region == target {
            0
        } else if region.y == 0 {
            // If the region's Y coordinate is 0, the geologic index is its X coordinate times 16807.
            region.x * 16807
        } else if region.x == 0 {
            // If the region's X coordinate is 0, the geologic index is its Y coordinate times 48271.
            region.y * 48271
        } else {
            let gi_1 = erosion_level(regions[region.left()], depth);
            let gi_2 = erosion_level(regions[region.up()], depth);
            gi_1 * gi_2
        };
    }
    Ok(regions)
}

fn risk(regions: &GeologicMap, depth: UInt) -> UInt {
    regions
        .cells()
        .map(|val| erosion_level(*val, depth) % 3)
        .sum()
}

fn erosion_map(geologic_map: GeologicMap, depth: UInt) -> ErosionMap {
    geologic_map.map(|x| match erosion_level(x, depth) % 3 {
        0 => RegionErosion::Rocky,
        1 => RegionErosion::Wet,
        2 => RegionErosion::Narrow,
        val => panic!("Unexpected value {val}"),
    })
}

fn erosion_level(val: UInt, depth: UInt) -> UInt {
    (val + depth) % 20183
}

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
enum Equipment {
    Neither,
    Torch,
    Gear,
}

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
struct State {
    coordinate: Coordinate,
    equipment: Equipment,
}

fn find(erosion_map: &ErosionMap, target: Coordinate) -> Option<usize> {
    let start = State {
        coordinate: Coordinate::zero(),
        equipment: Equipment::Torch,
    };

    // ---- here should be functions but I'm too lazy to forward context
    let toggle_equipment = |cur: Equipment, coordinate: Coordinate| -> Equipment {
        let region = erosion_map[coordinate];
        use Equipment::*;
        use RegionErosion::*;
        match (region, cur) {
            (Rocky, Torch) => Gear,
            (Rocky, Gear) => Torch,
            (Narrow, Torch) => Neither,
            (Narrow, Neither) => Torch,
            (Wet, Gear) => Neither,
            (Wet, Neither) => Gear,
            _ => panic!("invalid state"),
        }
    };

    let is_applicable = |equipment: Equipment, coordinate: Coordinate| -> bool {
        if coordinate == target {
            return equipment == Equipment::Torch;
        }
        let region = erosion_map[coordinate];
        use Equipment::*;
        use RegionErosion::*;
        match region {
            Rocky => matches!(equipment, Gear | Torch),
            Narrow => matches!(equipment, Torch | Neither),
            Wet => matches!(equipment, Gear | Neither),
        }
    };
    // ----
    let moves = |state: &State| {
        let mut next = Vec::new();
        let mut equip = state.equipment;
        for (region, _) in erosion_map.neighbors(state.coordinate) {
            for step_time in [1, 8] {
                if is_applicable(equip, region) {
                    let adj_state = State {
                        coordinate: region,
                        equipment: equip,
                    };
                    next.push((adj_state, step_time));
                }
                equip = toggle_equipment(equip, state.coordinate);
            }
        }
        next
    };
    search::dijkstra(start, moves, |state| state.coordinate == target)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example1() -> Result<()> {
        let cave = parse("depth: 510\ntarget: 10,10")?;
        assert_eq!(part1(&cave)?, 114);
        Ok(())
    }

    #[test]
    fn example2() -> Result<()> {
        let cave = parse("depth: 510\ntarget: 10,10")?;
        assert_eq!(part2(&cave)?, 45);
        Ok(())
    }
}

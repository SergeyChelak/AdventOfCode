use algo::Point2d;
use launcher::{ExitCode, Result};

use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};

fn main() -> ExitCode {
    launcher::run("Day 22: Mode Maze", parse, part1, part2)
}

type UInt = usize;
type Coordinate = Point2d<UInt>;
type GeologicMap = Vec<Vec<UInt>>;
type ErosionMap = Vec<Vec<RegionErosion>>;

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
        .and_then(|value| Coordinate::parse_csv(value).ok())
        .ok_or_else(|| format!("unknown target `{target}`"))?;
    Ok(Cave { depth, target })
}

fn part1(cave: &Cave) -> Result<UInt> {
    let map = geologic_map(
        cave.target.y + 1,
        cave.target.x + 1,
        cave.depth,
        cave.target,
    );
    Ok(risk(&map, cave.depth))
}

fn part2(cave: &Cave) -> Result<usize> {
    let rate = 20;
    let geologic_map = geologic_map(
        1 + rate * cave.target.y,
        1 + rate * cave.target.x,
        cave.depth,
        cave.target,
    );
    let erosion_map = erosion_map(&geologic_map, cave.depth);
    // dump(&erosion_map);
    // the way starts with the torch, which cannot be used in a wet region
    if matches!(erosion_map[0][0], RegionErosion::Wet) {
        return Err("the mouth of the cave is wet".into());
    }
    find(&erosion_map, cave.target).ok_or("the target is not reachable".into())
}

fn geologic_map(rows: usize, cols: usize, depth: UInt, target: Coordinate) -> GeologicMap {
    let (x, y) = (target.x, target.y);
    let mut regions = GeologicMap::with_capacity(rows);
    for row in 0..rows {
        let mut arr = Vec::with_capacity(cols);
        for col in 0..cols {
            if (col, row) == (0, 0) || (col, row) == (x, y) {
                arr.push(0);
                continue;
            }
            // If the region's Y coordinate is 0, the geologic index is its X coordinate times 16807.
            if row == 0 {
                arr.push(col * 16807);
                continue;
            }
            // If the region's X coordinate is 0, the geologic index is its Y coordinate times 48271.
            if col == 0 {
                arr.push(row * 48271);
                continue;
            }
            let gi_1 = erosion_level(arr[col - 1], depth);
            let gi_2 = erosion_level(regions.last().unwrap()[col], depth);
            arr.push(gi_1 * gi_2);
        }
        regions.push(arr);
    }
    regions
}

fn risk(regions: &GeologicMap, depth: UInt) -> UInt {
    regions
        .iter()
        .flatten()
        .map(|val| erosion_level(*val, depth) % 3)
        .sum()
}

fn erosion_map(geologic_map: &GeologicMap, depth: UInt) -> ErosionMap {
    geologic_map
        .iter()
        .map(|row| {
            row.iter()
                .map(|x| erosion_level(*x, depth) % 3)
                .map(|val| match val {
                    0 => RegionErosion::Rocky,
                    1 => RegionErosion::Wet,
                    2 => RegionErosion::Narrow,
                    _ => panic!("Unexpected value {val}"),
                })
                .collect::<Vec<RegionErosion>>()
        })
        .collect()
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

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
struct QueueItem {
    weight: UInt,
    state: State,
}

impl Ord for QueueItem {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .weight
            .cmp(&self.weight)
            .then(self.state.cmp(&other.state))
    }
}

// `PartialOrd` needs to be implemented as well.
impl PartialOrd for QueueItem {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn find(erosion_map: &ErosionMap, target: Coordinate) -> Option<usize> {
    let mut weights = HashMap::<State, usize>::new();
    let start = State {
        coordinate: Coordinate::zero(),
        equipment: Equipment::Torch,
    };
    weights.insert(start, 0);

    // ---- here should be functions but I'm too lazy to forward context
    let rows = erosion_map.len();
    let cols = erosion_map[rows - 1].len();
    let get_adjacent = |coord: Coordinate| {
        let mut arr = Vec::new();
        if coord.x > 0 {
            arr.push(modified_coordinate(coord, Some(Modification::Dec), None));
        }
        if coord.x < cols - 1 {
            arr.push(modified_coordinate(coord, Some(Modification::Inc), None));
        }
        if coord.y > 0 {
            arr.push(modified_coordinate(coord, None, Some(Modification::Dec)));
        }
        if coord.y < rows - 1 {
            arr.push(modified_coordinate(coord, None, Some(Modification::Inc)));
        }
        arr
    };

    let toggle_equipment = |cur: Equipment, coordinate: Coordinate| -> Equipment {
        let region = erosion_map[coordinate.y][coordinate.x];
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
        let region = erosion_map[coordinate.y][coordinate.x];
        use Equipment::*;
        use RegionErosion::*;
        match region {
            Rocky => matches!(equipment, Gear | Torch),
            Narrow => matches!(equipment, Torch | Neither),
            Wet => matches!(equipment, Gear | Neither),
        }
    };
    // ----
    let mut queue: BinaryHeap<QueueItem> = BinaryHeap::new();
    queue.push(QueueItem {
        weight: 0,
        state: start,
    });
    while let Some(item) = queue.pop() {
        let state = item.state;
        if state.coordinate == target {
            return Some(item.weight);
        }
        let state_time = *weights
            .get(&state)
            .expect("that should be unreachable of something wrong with implementation");
        let adjacent = get_adjacent(state.coordinate);
        let mut equip = state.equipment;
        for region in adjacent {
            for step_time in [1, 8] {
                if is_applicable(equip, region) {
                    let adj_state = State {
                        coordinate: region,
                        equipment: equip,
                    };
                    let adj_old_time = weights.get(&adj_state).copied().unwrap_or(usize::MAX);
                    let adj_new_time = state_time + step_time;
                    if adj_new_time < adj_old_time {
                        weights.insert(adj_state, adj_new_time);
                        queue.push(QueueItem {
                            weight: adj_new_time,
                            state: adj_state,
                        });
                    }
                }
                equip = toggle_equipment(equip, state.coordinate);
            }
        }
    }
    None
}

enum Modification {
    Inc,
    Dec,
}

fn modified_coordinate(
    coordinate: Coordinate,
    x_mod: Option<Modification>,
    y_mod: Option<Modification>,
) -> Coordinate {
    let mut new = coordinate;
    let calc = |val: UInt, modification: Modification| match modification {
        Modification::Dec => val - 1,
        Modification::Inc => val + 1,
    };
    if let Some(m) = x_mod {
        new.x = calc(new.x, m);
    }
    if let Some(m) = y_mod {
        new.y = calc(new.y, m);
    }
    new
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

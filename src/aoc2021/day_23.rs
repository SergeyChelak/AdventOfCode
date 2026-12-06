use crate::solution::Solution;
use crate::utils::*;

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::io;

// #############
// #...........#   hallway cells 0..=10
// ###B#C#B#D###   room doors at hallway cells 2, 4, 6, 8
//   #A#D#C#A#

const HALLWAY_LEN: usize = 11;
const ROOM_COUNT: usize = 4;
const MAX_DEPTH: usize = 4;

/// 0 for `A` .. 3 for `D`; it is also the index of the destination room.
type Kind = u8;
type Cell = Option<Kind>;

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Burrow {
    hallway: [Cell; HALLWAY_LEN],
    /// Every room from the door down; only the first `depth` cells are used.
    rooms: [[Cell; MAX_DEPTH]; ROOM_COUNT],
    depth: usize,
}

impl Burrow {
    fn parse<S: AsRef<str>>(lines: &[S]) -> Option<Self> {
        let rows = lines
            .iter()
            .map(|line| {
                line.as_ref()
                    .bytes()
                    .filter(|ch| (b'A'..=b'D').contains(ch))
                    .map(|ch| ch - b'A')
                    .collect::<Vec<Kind>>()
            })
            .filter(|row| !row.is_empty())
            .collect::<Vec<_>>();
        if rows.is_empty() || rows.len() > MAX_DEPTH || rows.iter().any(|r| r.len() != ROOM_COUNT) {
            return None;
        }
        let mut rooms = [[None; MAX_DEPTH]; ROOM_COUNT];
        for (slot, row) in rows.iter().enumerate() {
            for (room, kind) in row.iter().enumerate() {
                rooms[room][slot] = Some(*kind);
            }
        }
        Some(Self {
            hallway: [None; HALLWAY_LEN],
            rooms,
            depth: rows.len(),
        })
    }

    fn is_organized(&self) -> bool {
        self.rooms.iter().enumerate().all(|(room, cells)| {
            cells[..self.depth]
                .iter()
                .all(|cell| cell.is_some_and(|kind| kind as usize == room))
        })
    }

    /// Every burrow reachable with one move, with the energy the move takes.
    ///
    /// A move leads either from a room to the hallway or from the hallway to the
    /// destination room; a room-to-room walk is a pair of such moves of the same cost.
    fn moves(&self) -> Vec<(Self, usize)> {
        let mut moves = Vec::new();
        for (x, cell) in self.hallway.iter().enumerate() {
            let Some(kind) = *cell else {
                continue;
            };
            let room = kind as usize;
            let Some(slot) = self.free_slot(room) else {
                continue;
            };
            if !self.is_hallway_free(x, door(room)) {
                continue;
            }
            let mut next = *self;
            next.hallway[x] = None;
            next.rooms[room][slot] = Some(kind);
            moves.push((next, energy(kind, x, room, slot)));
        }
        for room in 0..ROOM_COUNT {
            let Some((slot, kind)) = self.leaving(room) else {
                continue;
            };
            for x in 0..HALLWAY_LEN {
                if is_door(x) || !self.is_hallway_free(door(room), x) {
                    continue;
                }
                let mut next = *self;
                next.rooms[room][slot] = None;
                next.hallway[x] = Some(kind);
                moves.push((next, energy(kind, x, room, slot)));
            }
        }
        moves
    }

    /// The deepest free cell of the room, unless the room still holds a stranger.
    fn free_slot(&self, room: usize) -> Option<usize> {
        let cells = &self.rooms[room][..self.depth];
        if cells.iter().flatten().any(|kind| *kind as usize != room) {
            return None;
        }
        cells.iter().rposition(|cell| cell.is_none())
    }

    /// The top amphipod of the room, if it or anyone below it has to leave.
    fn leaving(&self, room: usize) -> Option<(usize, Kind)> {
        let cells = &self.rooms[room][..self.depth];
        let slot = cells.iter().position(|cell| cell.is_some())?;
        if cells[slot..]
            .iter()
            .flatten()
            .all(|kind| *kind as usize == room)
        {
            return None;
        }
        Some((slot, cells[slot]?))
    }

    /// Checks the hallway cells on the way from `from` to `to`, `from` itself excluded.
    fn is_hallway_free(&self, from: usize, to: usize) -> bool {
        (from.min(to)..=from.max(to)).all(|x| x == from || self.hallway[x].is_none())
    }
}

fn door(room: usize) -> usize {
    2 + 2 * room
}

fn is_door(x: usize) -> bool {
    (0..ROOM_COUNT).any(|room| door(room) == x)
}

/// Energy to walk between hallway cell `x` and cell `slot` of `room`.
fn energy(kind: Kind, x: usize, room: usize, slot: usize) -> usize {
    (x.abs_diff(door(room)) + slot + 1) * 10usize.pow(kind as u32)
}

/// Dijkstra over burrow states.
fn min_energy(initial: Burrow) -> Option<usize> {
    let mut best = HashMap::from([(initial, 0)]);
    let mut queue = BinaryHeap::from([Reverse((0, initial))]);
    while let Some(Reverse((spent, burrow))) = queue.pop() {
        if burrow.is_organized() {
            return Some(spent);
        }
        if best.get(&burrow).is_some_and(|known| *known < spent) {
            continue;
        }
        for (next, cost) in burrow.moves() {
            let total = spent + cost;
            let known = best.entry(next).or_insert(usize::MAX);
            if total < *known {
                *known = total;
                queue.push(Reverse((total, next)));
            }
        }
    }
    None
}

pub struct AoC2021_23 {
    input: Vec<String>,
}

impl AoC2021_23 {
    pub fn new() -> io::Result<Self> {
        let input = read_file_as_lines("input/aoc2021_23")?;
        Ok(Self { input })
    }
}

impl Solution for AoC2021_23 {
    fn part_one(&self) -> String {
        Burrow::parse(&self.input)
            .and_then(min_energy)
            .map(|x| x.to_string())
            .unwrap_or_else(not_found)
    }

    fn part_two(&self) -> String {
        let mut lines = self.input.clone();
        lines.insert(3, "  #D#C#B#A#".to_string());
        lines.insert(4, "  #D#B#A#C#".to_string());
        Burrow::parse(&lines)
            .and_then(min_energy)
            .map(|x| x.to_string())
            .unwrap_or_else(not_found)
    }

    fn description(&self) -> String {
        "Day 23: Amphipod".to_string()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn aoc2021_23_input_load_test() -> io::Result<()> {
        let sol = make_solution()?;
        assert!(!sol.input.is_empty());
        Ok(())
    }

    #[test]
    fn aoc2021_23_correctness_part_1() -> io::Result<()> {
        let sol = make_solution()?;
        assert_eq!(sol.part_one(), "15385");
        Ok(())
    }

    #[test]
    fn aoc2021_23_correctness_part_2() -> io::Result<()> {
        let sol = make_solution()?;
        assert_eq!(sol.part_two(), "49803");
        Ok(())
    }

    #[test]
    fn aoc2021_23_case_1() {
        assert_eq!(make_test_solution().part_one(), "12521");
    }

    #[test]
    fn aoc2021_23_case_2() {
        assert_eq!(make_test_solution().part_two(), "44169");
    }

    fn make_solution() -> io::Result<AoC2021_23> {
        AoC2021_23::new()
    }

    fn make_test_solution() -> AoC2021_23 {
        let input = [
            "#############",
            "#...........#",
            "###B#C#B#D###",
            "  #A#D#C#A#",
            "  #########",
        ];
        AoC2021_23 {
            input: input.iter().map(|s| s.to_string()).collect(),
        }
    }
}

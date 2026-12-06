use algo::{Direction, Grid, Point2d};
use launcher::{ExitCode, Result};

use std::collections::{HashMap, HashSet};

fn main() -> ExitCode {
    launcher::run("Day 15: Beverage Bandits", parse, part1, part2)
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum UnitType {
    Elf,
    Goblin,
}

#[derive(Clone, Copy, Debug)]
enum Elem {
    Unit(UnitType, i32),
    Wall,
    Empty,
}

enum AttackOutcome {
    None,
    Died(UnitType),
    Loss,
}

impl AttackOutcome {
    #[allow(clippy::match_like_matches_macro)]
    fn is_some(&self) -> bool {
        match self {
            Self::None => false,
            _ => true,
        }
    }

    fn is_elf_died(&self) -> bool {
        match self {
            Self::Died(unit_type) => *unit_type == UnitType::Elf,
            _ => false,
        }
    }
}

const INITIAL_HIT_POINTS: i32 = 200;
const DEFAULT_ATTACK_POWER: i32 = 3;

type Maze = Grid<Elem, usize>;
type Coordinate = Point2d<usize>;

struct Battlefield {
    maze: Maze,
    attack_power_elf: i32,
    attack_power_goblin: i32,
}

impl Battlefield {
    fn new(maze: &Maze, attack_power_elf: i32, attack_power_goblin: i32) -> Self {
        Self {
            maze: maze.clone(),
            attack_power_elf,
            attack_power_goblin,
        }
    }

    fn outcome(&mut self) -> i32 {
        let rounds = self
            .combat(true)
            .expect("Empty result isn't expected for 1st part");
        let hp = self.total_hp();
        // don't take into account round in which combat ends
        (rounds - 1) * hp
    }

    fn is_elves_alive(&mut self) -> Option<i32> {
        let rounds = self.combat(false)?;
        let hp = self.total_hp();
        Some((rounds - 1) * hp)
    }

    fn combat(&mut self, is_elf_death_allowed: bool) -> Option<i32> {
        let mut rounds = 0;
        loop {
            let mut has_moves = false;
            let units_coords = self.unit_positions();
            for pos in units_coords {
                let mut outcome = self.try_attack(&pos);
                if outcome.is_some() {
                    has_moves = true;
                } else if let Some(next_step) = self.next_step(pos) {
                    let Elem::Empty = self.maze[next_step] else {
                        panic!("Unexpected elem type for step: {:?}", self.maze[next_step])
                    };
                    self.maze[next_step] = self.maze[pos];
                    self.maze[pos] = Elem::Empty;
                    outcome = self.try_attack(&next_step);
                    has_moves = true;
                }
                if !is_elf_death_allowed && outcome.is_elf_died() {
                    return None;
                }
            }
            if has_moves {
                rounds += 1;
                continue;
            }
            break Some(rounds);
        }
    }

    fn try_attack(&mut self, pos: &Coordinate) -> AttackOutcome {
        let mut outcome = AttackOutcome::None;
        let Some(enemy_pos) = self.attack_position(pos) else {
            return outcome;
        };
        let Elem::Unit(elem_type, hp) = self.maze[enemy_pos] else {
            panic!(
                "Unexpected elem type for attack: {:?}",
                self.maze[enemy_pos]
            )
        };
        let new_hp = hp - self.get_attack_power(pos);
        let updated_item = if new_hp > 0 {
            outcome = AttackOutcome::Loss;
            Elem::Unit(elem_type, new_hp)
        } else {
            outcome = AttackOutcome::Died(elem_type);
            Elem::Empty
        };
        self.maze[enemy_pos] = updated_item;
        outcome
    }

    fn get_attack_power(&self, pos: &Coordinate) -> i32 {
        match self.maze[*pos] {
            Elem::Unit(elem_type, _) => {
                if elem_type == UnitType::Goblin {
                    self.attack_power_goblin
                } else {
                    self.attack_power_elf
                }
            }
            _ => panic!("Attack power not applicable for non unit element"),
        }
    }

    fn total_hp(&self) -> i32 {
        self.maze
            .cells()
            .map(|elem| match elem {
                Elem::Unit(_, hp) => 0.max(*hp),
                _ => 0,
            })
            .sum()
    }

    fn unit_positions(&self) -> Vec<Coordinate> {
        self.maze
            .iter()
            .filter(|(_, elem)| matches!(elem, Elem::Unit(_, _)))
            .map(|(pos, _)| pos)
            .collect()
    }

    fn next_step(&self, pos: Coordinate) -> Option<Coordinate> {
        let Elem::Unit(original_type, _) = self.maze[pos] else {
            return None;
        };
        let mut visited: HashSet<Coordinate> = HashSet::new();
        let mut cur = vec![pos];
        let mut enemy: Option<Coordinate> = None;
        let mut path: HashMap<Coordinate, Coordinate> = HashMap::new();
        loop {
            let mut next: Vec<Coordinate> = Vec::new();
            for root in &cur {
                visited.insert(*root);
                self.get_adjacent(root, |elem| match elem {
                    Elem::Wall => false,
                    Elem::Empty => true,
                    Elem::Unit(unit_type, _) => *unit_type != original_type,
                })
                .iter()
                .filter(|p| !visited.contains(p))
                .for_each(|p| {
                    if next.contains(p) {
                        return;
                    }
                    if let Elem::Unit(_, _) = self.maze[*p] {
                        enemy = enemy.or(Some(*p));
                    }
                    path.entry(*p).or_insert(*root);
                    next.push(*p);
                });
            }
            if enemy.is_some() || next.is_empty() {
                break;
            }
            cur = next;
        }
        let mut enemy_pos = enemy?;
        while let Some(p) = path.get(&enemy_pos) {
            if path.contains_key(p) {
                enemy_pos = *p;
            } else {
                break;
            }
        }
        Some(enemy_pos)
    }

    fn attack_position(&self, pos: &Coordinate) -> Option<Coordinate> {
        let Elem::Unit(pos_type, _) = self.maze[*pos] else {
            return None;
        };
        let adj = self.get_adjacent(pos, |elem| match elem {
            Elem::Empty | Elem::Wall => false,
            Elem::Unit(unit_type, _) => pos_type != *unit_type,
        });
        let min = adj
            .iter()
            .map(|p| match self.maze[*p] {
                Elem::Unit(_, hp) => hp,
                _ => panic!("Unexpected element type for attack"),
            })
            .min()?;
        adj.into_iter().find(|p| {
            let Elem::Unit(_, hp) = self.maze[*p] else {
                return false;
            };
            hp == min
        })
    }

    fn get_adjacent<T>(&self, pos: &Coordinate, criteria: T) -> Vec<Coordinate>
    where
        T: Fn(&Elem) -> bool,
    {
        // order is matter!
        let reading_order = [
            Direction::Up,
            Direction::Left,
            Direction::Right,
            Direction::Down,
        ];
        reading_order
            .into_iter()
            .filter_map(|direction| self.maze.neighbor(*pos, direction))
            .filter(|(_, elem)| criteria(elem))
            .map(|(adjacent, _)| adjacent)
            .collect()
    }
}

fn parse(input: &str) -> Result<Maze> {
    input.parse::<Grid<char, usize>>()?.try_map(|ch| match ch {
        '#' => Ok(Elem::Wall),
        '.' => Ok(Elem::Empty),
        'E' => Ok(Elem::Unit(UnitType::Elf, INITIAL_HIT_POINTS)),
        'G' => Ok(Elem::Unit(UnitType::Goblin, INITIAL_HIT_POINTS)),
        _ => Err(format!("unexpected char `{ch}`").into()),
    })
}

fn part1(maze: &Maze) -> Result<i32> {
    let mut battlefield = Battlefield::new(maze, DEFAULT_ATTACK_POWER, DEFAULT_ATTACK_POWER);
    Ok(battlefield.outcome())
}

fn part2(maze: &Maze) -> Result<i32> {
    let mut attack_power_elf = 4;
    let mut outcome = None;
    while attack_power_elf < 1000 {
        let mut battlefield = Battlefield::new(maze, attack_power_elf, DEFAULT_ATTACK_POWER);
        if let Some(val) = battlefield.is_elves_alive() {
            outcome = Some(val);
            break;
        }
        attack_power_elf += 1;
    }
    outcome.ok_or("no attack power lets all the elves survive".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex1_1() -> Result<()> {
        #[rustfmt::skip]
        let input = [
            "#######", 
            "#G..#E#", 
            "#E#E.E#", 
            "#G.##.#", 
            "#...#E#", 
            "#...E.#", 
            "#######",
        ];
        test_part1(&input, 36334)
    }

    #[test]
    fn ex1_2() -> Result<()> {
        #[rustfmt::skip]
        let input = [
            "#######",
            "#E..EG#",
            "#.#G.E#",
            "#E.##E#",
            "#G..#.#",
            "#..E#.#",
            "#######",
        ];
        test_part1(&input, 39514)
    }

    #[test]
    fn ex1_3() -> Result<()> {
        #[rustfmt::skip]
        let input = [
            "#######",
            "#E.G#.#",
            "#.#G..#",
            "#G.#.G#",
            "#G..#.#",
            "#...E.#",
            "#######",
        ];
        test_part1(&input, 27755)
    }

    #[test]
    fn ex1_5() -> Result<()> {
        #[rustfmt::skip]
        let input = [
            "#########",
            "#G......#",
            "#.E.#...#",
            "#..##..G#",
            "#...##..#",
            "#...#...#",
            "#.G...G.#",
            "#.....G.#",
            "#########",
        ];
        test_part1(&input, 18740)
    }

    fn test_part1(input: &[&str], expected: i32) -> Result<()> {
        let maze = parse(&input.join("\n"))?;
        assert_eq!(part1(&maze)?, expected);
        Ok(())
    }
}

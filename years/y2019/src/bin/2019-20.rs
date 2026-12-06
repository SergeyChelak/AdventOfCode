use algo::{Direction, Point2d};
use launcher::{ExitCode, Result};

use std::collections::{HashMap, HashSet, VecDeque};

fn main() -> ExitCode {
    launcher::run("Day 20: Donut Maze", parse, part1, part2)
}

const PORTAL_IN: &str = "AA";
const PORTAL_OUT: &str = "ZZ";

type Int = usize;
type Point = Point2d<Int>;
type PortalMap = HashMap<String, Vec<Point>>;

enum MazeElement {
    Open,
    Portal(String),
}

struct Maze {
    points: HashMap<Point, MazeElement>,
    portals: PortalMap,
    rows: usize,
    cols: usize,
}

impl Maze {
    fn parse<T: AsRef<str>>(lines: &[T]) -> Result<Self> {
        let matrix = lines
            .iter()
            .map(|val| val.as_ref())
            .map(|s| s.chars().collect::<Vec<_>>())
            .collect::<Vec<_>>();
        let rows = matrix.len();
        let cols = matrix.last().ok_or("the maze is empty")?.len();
        if matrix.iter().any(|row| row.len() != cols) {
            return Err("lines of different length".into());
        }

        let mut points = HashMap::new();
        let mut portals = PortalMap::new();
        for (y, row) in matrix.iter().enumerate() {
            for (x, ch) in row.iter().enumerate() {
                if *ch != '.' {
                    continue;
                }
                // the name of a portal is looked for two tiles away on every side
                if x < 2 || y < 2 || x + 2 >= cols || y + 2 >= rows {
                    return Err(
                        format!("open tile at the edge: line {}, column {}", y + 1, x + 1).into(),
                    );
                }
                let point = Point::new(x, y);
                let Some(portal_name) = Self::parse_portal_name(&matrix, &point) else {
                    points.insert(point, MazeElement::Open);
                    continue;
                };
                let entry = portals.entry(portal_name.clone()).or_default();
                entry.push(point);
                points.insert(point, MazeElement::Portal(portal_name));
            }
        }
        let maze = Self {
            points,
            portals,
            rows,
            cols,
        };
        maze.check_portals()?;
        Ok(maze)
    }

    /// What the search relies on: the maze is entered and left through one tile each,
    /// every other portal joins a tile of the inner edge with a tile of the outer one.
    fn check_portals(&self) -> Result<()> {
        for (name, tiles) in &self.portals {
            let is_gate = name == PORTAL_IN || name == PORTAL_OUT;
            let is_valid = match tiles.as_slice() {
                [_] => is_gate,
                [a, b] => !is_gate && self.is_inner(a) != self.is_inner(b),
                _ => false,
            };
            if !is_valid {
                return Err(format!("unexpected placement of portal `{name}`").into());
            }
        }
        Ok(())
    }

    fn parse_portal_name<T: AsRef<[char]>>(matrix: &[T], point: &Point) -> Option<String> {
        Direction::all()
            .iter()
            .filter_map(|dir| {
                let pos_a = point.moved_by(dir);
                let pos_b = pos_a.moved_by(dir);

                let val = match dir {
                    Direction::Up | Direction::Left => [pos_b, pos_a],
                    _ => [pos_a, pos_b],
                };
                let val = val
                    .iter()
                    .map(|p| (matrix[p.y].as_ref())[p.x])
                    .collect::<Vec<_>>();
                if val.iter().all(|c| c.is_ascii_uppercase()) {
                    return Some(val.iter().collect::<String>());
                }
                None
            })
            .next_back()
    }

    fn shortest_distance_portals(&self) -> Option<usize> {
        let element_filter = |_p: &Point, _elem: &MazeElement, _level: usize| -> bool { true };
        let level_calculator = |_p: &Point, _level: usize| 0;
        self.search(element_filter, level_calculator)
    }

    fn shortest_distance_recursive(&self) -> Option<usize> {
        let element_filter = |p: &Point, elem: &MazeElement, level: usize| -> bool {
            match elem {
                MazeElement::Portal(name) if name == PORTAL_OUT => level == 0,
                MazeElement::Portal(name) if name == PORTAL_IN => level == 0,
                MazeElement::Portal(_) if level == 0 => self.is_inner(p),
                _ => true,
            }
        };

        let level_calculator = |p: &Point, level: usize| {
            if self.is_inner(p) {
                level - 1
            } else {
                level + 1
            }
        };
        self.search(element_filter, level_calculator)
    }

    fn search<EF, LC>(&self, element_filter: EF, level_calculator: LC) -> Option<usize>
    where
        EF: Fn(&Point, &MazeElement, usize) -> bool,
        LC: Fn(&Point, usize) -> usize,
    {
        let target = *self.portal_to_position(PORTAL_OUT)?;
        let start = self.portal_to_position(PORTAL_IN)?;

        let mut queue = VecDeque::new();
        queue.push_back((*start, 0, 0));

        let mut seen = HashSet::new();

        while let Some((pos, level, steps)) = queue.pop_front() {
            seen.insert((pos, level));

            let next_steps = steps + 1;
            for p in Direction::all()
                .iter()
                .map(|dir| pos.moved_by(dir))
                .filter(|p| {
                    let Some(elem) = self.points.get(p) else {
                        return false;
                    };
                    element_filter(p, elem, level)
                })
                .filter(|p| !seen.contains(&(*p, level)))
            {
                if p == target {
                    return Some(next_steps);
                }
                queue.push_back((p, level, next_steps));
            }

            match self.points.get(&pos).expect("Unreachable (1)") {
                MazeElement::Open => {
                    continue;
                }
                MazeElement::Portal(name) if name == PORTAL_IN => {
                    continue;
                }
                MazeElement::Portal(name) if name == PORTAL_OUT => {
                    assert!(level > 0);
                    continue;
                }
                MazeElement::Portal(name) => {
                    let next_pos = self
                        .portals
                        .get(name)
                        .expect("Unreachable (2)")
                        .iter()
                        .rfind(|val| **val != pos)
                        .expect("Unreachable (3)");
                    let next_level = level_calculator(next_pos, level);
                    if seen.contains(&(*next_pos, next_level)) {
                        continue;
                    }
                    queue.push_back((*next_pos, next_level, next_steps));
                }
            }
        }
        None
    }

    fn is_inner(&self, point: &Point) -> bool {
        let offset = 3;
        (offset..self.rows - offset).contains(&point.y)
            && (offset..self.cols - offset).contains(&point.x)
    }

    fn portal_to_position(&self, portal_name: &str) -> Option<&Point> {
        let array = self.portals.get(portal_name)?;
        assert_eq!(array.len(), 1);
        array.last()
    }
}

fn parse(input: &str) -> Result<Maze> {
    let lines = input.lines().collect::<Vec<_>>();
    Maze::parse(&lines)
}

fn part1(maze: &Maze) -> Result<usize> {
    maze.shortest_distance_portals()
        .ok_or("no path to the exit".into())
}

fn part2(maze: &Maze) -> Result<usize> {
    maze.shortest_distance_recursive()
        .ok_or("no path to the exit".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_1() -> Result<()> {
        let input = [
            "         A           ",
            "         A           ",
            "  #######.#########  ",
            "  #######.........#  ",
            "  #######.#######.#  ",
            "  #######.#######.#  ",
            "  #######.#######.#  ",
            "  #####  B    ###.#  ",
            "BC...##  C    ###.#  ",
            "  ##.##       ###.#  ",
            "  ##...DE  F  ###.#  ",
            "  #####    G  ###.#  ",
            "  #########.#####.#  ",
            "DE..#######...###.#  ",
            "  #.#########.###.#  ",
            "FG..#########.....#  ",
            "  ###########.#####  ",
            "             Z       ",
            "             Z       ",
        ];
        let maze = Maze::parse(&input)?;
        assert_eq!(maze.shortest_distance_portals(), Some(23));
        Ok(())
    }

    #[test]
    fn case_2() -> Result<()> {
        let maze = Maze::parse(&make_test_input())?;
        assert_eq!(part2(&maze)?, 396);
        Ok(())
    }

    fn make_test_input() -> Vec<&'static str> {
        [
            "             Z L X W       C                 ",
            "             Z P Q B       K                 ",
            "  ###########.#.#.#.#######.###############  ",
            "  #...#.......#.#.......#.#.......#.#.#...#  ",
            "  ###.#.#.#.#.#.#.#.###.#.#.#######.#.#.###  ",
            "  #.#...#.#.#...#.#.#...#...#...#.#.......#  ",
            "  #.###.#######.###.###.#.###.###.#.#######  ",
            "  #...#.......#.#...#...#.............#...#  ",
            "  #.#########.#######.#.#######.#######.###  ",
            "  #...#.#    F       R I       Z    #.#.#.#  ",
            "  #.###.#    D       E C       H    #.#.#.#  ",
            "  #.#...#                           #...#.#  ",
            "  #.###.#                           #.###.#  ",
            "  #.#....OA                       WB..#.#..ZH",
            "  #.###.#                           #.#.#.#  ",
            "CJ......#                           #.....#  ",
            "  #######                           #######  ",
            "  #.#....CK                         #......IC",
            "  #.###.#                           #.###.#  ",
            "  #.....#                           #...#.#  ",
            "  ###.###                           #.#.#.#  ",
            "XF....#.#                         RF..#.#.#  ",
            "  #####.#                           #######  ",
            "  #......CJ                       NM..#...#  ",
            "  ###.#.#                           #.###.#  ",
            "RE....#.#                           #......RF",
            "  ###.###        X   X       L      #.#.#.#  ",
            "  #.....#        F   Q       P      #.#.#.#  ",
            "  ###.###########.###.#######.#########.###  ",
            "  #.....#...#.....#.......#...#.....#.#...#  ",
            "  #####.#.###.#######.#######.###.###.#.#.#  ",
            "  #.......#.......#.#.#.#.#...#...#...#.#.#  ",
            "  #####.###.#####.#.#.#.#.###.###.#.###.###  ",
            "  #.......#.....#.#...#...............#...#  ",
            "  #############.#.#.###.###################  ",
            "               A O F   N                     ",
            "               A A D   M                     ",
        ]
        .to_vec()
    }
}

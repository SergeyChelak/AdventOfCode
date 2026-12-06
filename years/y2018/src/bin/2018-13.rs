use algo::Point2d;
use launcher::{ExitCode, Result};

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

fn main() -> ExitCode {
    launcher::run("Day 13: Mine Cart Madness", parse, part1, part2)
}

enum TrackError {
    UnexpectedValue(char),
}

impl From<TrackError> for String {
    fn from(value: TrackError) -> Self {
        match value {
            TrackError::UnexpectedValue(ch) => format!("Unexpected character #{}", ch as u8),
        }
    }
}

#[derive(Debug, PartialEq)]
enum TrackElement {
    CurveLeft,
    CurveRight,
    HorizontalPath,
    VerticalPath,
    Intersection,
    None,
}

impl TryFrom<char> for TrackElement {
    type Error = TrackError;

    fn try_from(value: char) -> std::result::Result<Self, Self::Error> {
        match value {
            '/' => Ok(Self::CurveRight),
            '\\' => Ok(Self::CurveLeft),
            '<' | '>' | '-' => Ok(Self::HorizontalPath),
            'v' | '^' | '|' => Ok(Self::VerticalPath),
            '+' => Ok(Self::Intersection),
            ' ' => Ok(Self::None),
            _ => Err(TrackError::UnexpectedValue(value)),
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl TryFrom<char> for Direction {
    type Error = TrackError;

    fn try_from(value: char) -> std::result::Result<Self, Self::Error> {
        match value {
            '<' => Ok(Self::Left),
            '>' => Ok(Self::Right),
            '^' => Ok(Self::Up),
            'v' => Ok(Self::Down),
            _ => Err(TrackError::UnexpectedValue(value)),
        }
    }
}

impl From<Direction> for TrackElement {
    fn from(val: Direction) -> Self {
        match val {
            Direction::Left | Direction::Right => TrackElement::HorizontalPath,
            Direction::Up | Direction::Down => TrackElement::VerticalPath,
        }
    }
}

type Coordinate = Point2d<usize>;

fn coordinate_cmp(a: &Coordinate, b: &Coordinate) -> Ordering {
    a.y.cmp(&b.y).then(a.x.cmp(&b.x))
}

type Track = Vec<Vec<TrackElement>>;

#[derive(Clone)]
struct Cart {
    direction: Direction,
    coordinate: Coordinate,
    phase: usize,
}

impl Cart {
    fn new(direction: Direction, coordinate: Coordinate) -> Self {
        Self {
            direction,
            coordinate,
            phase: 0,
        }
    }

    fn teak(&mut self, element: &TrackElement) -> Result<()> {
        let prev_direction = self.direction.clone();
        let mut is_step_needed = false;
        match (element, &self.direction) {
            (TrackElement::HorizontalPath, Direction::Left) => {
                self.coordinate.y -= 1;
            }
            (TrackElement::HorizontalPath, Direction::Right) => {
                self.coordinate.y += 1;
            }
            (TrackElement::VerticalPath, Direction::Up) => {
                self.coordinate.x -= 1;
            }
            (TrackElement::VerticalPath, Direction::Down) => {
                self.coordinate.x += 1;
            }
            (TrackElement::CurveRight, Direction::Up) => {
                self.direction = Direction::Right;
            }
            (TrackElement::CurveRight, Direction::Down) => {
                self.direction = Direction::Left;
            }
            (TrackElement::CurveRight, Direction::Left) => {
                self.direction = Direction::Down;
            }
            (TrackElement::CurveRight, Direction::Right) => {
                self.direction = Direction::Up;
            }
            (TrackElement::CurveLeft, Direction::Up) => {
                self.direction = Direction::Left;
            }
            (TrackElement::CurveLeft, Direction::Down) => {
                self.direction = Direction::Right;
            }
            (TrackElement::CurveLeft, Direction::Left) => {
                self.direction = Direction::Up;
            }
            (TrackElement::CurveLeft, Direction::Right) => {
                self.direction = Direction::Down;
            }
            (TrackElement::Intersection, _) => {
                self.phase %= 3;
                let new_direction = match self.phase {
                    0 => Some(Direction::Left),
                    2 => Some(Direction::Right),
                    _ => None,
                };
                if let Some(direction) = new_direction {
                    self.direction = match (&self.direction, &direction) {
                        (Direction::Up, Direction::Left) => Direction::Left,
                        (Direction::Up, Direction::Right) => Direction::Right,
                        (Direction::Down, Direction::Left) => Direction::Right,
                        (Direction::Down, Direction::Right) => Direction::Left,

                        (Direction::Left, Direction::Right) => Direction::Up,
                        (Direction::Left, Direction::Left) => Direction::Down,

                        (Direction::Right, Direction::Left) => Direction::Up,
                        (Direction::Right, Direction::Right) => Direction::Down,

                        _ => panic!("Shouldn't reach this branch"),
                    };
                } else {
                    is_step_needed = true;
                }
                self.phase += 1;
            }
            _ => {
                return Err(format!(
                    "invalid state: direction = {:?}, elem = {:?}",
                    self.direction, element
                )
                .into());
            }
        }
        is_step_needed |= prev_direction != self.direction;
        if is_step_needed {
            self.teak(&self.direction.clone().into())?;
        }
        Ok(())
    }
}

struct Mine {
    track: Track,
    carts: Vec<Cart>,
}

fn parse(input: &str) -> Result<Mine> {
    let mut carts: Vec<Cart> = Vec::new();
    let mut track: Track = Vec::new();
    for s in input.lines() {
        let mut row: Vec<TrackElement> = Vec::new();
        for ch in s.chars() {
            if let Ok(direction) = Direction::try_from(ch) {
                let x = track.len();
                let y = row.len();
                let coordinate = Coordinate { x, y };
                row.push(TrackElement::from(direction.clone()));
                let cart = Cart::new(direction, coordinate);
                carts.push(cart);
            } else {
                let elem = TrackElement::try_from(ch).map_err(String::from)?;
                row.push(elem);
            }
        }
        track.push(row);
    }
    Ok(Mine { track, carts })
}

fn part1(mine: &Mine) -> Result<String> {
    let mut carts = mine.carts.clone();
    let mut coordinates = carts
        .iter()
        .map(|elem| elem.coordinate)
        .collect::<HashSet<Coordinate>>();
    'outer: loop {
        carts.sort_by(|a, b| coordinate_cmp(&a.coordinate, &b.coordinate));
        for cart in carts.iter_mut() {
            let coordinate = &cart.coordinate;
            coordinates.remove(coordinate);
            let elem = &mine.track[coordinate.x][coordinate.y];
            cart.teak(elem)?;
            let coordinate = &cart.coordinate;
            if coordinates.contains(coordinate) {
                break 'outer Ok(format!("{},{}", coordinate.y, coordinate.x));
            }
            coordinates.insert(*coordinate);
        }
    }
}

fn part2(mine: &Mine) -> Result<String> {
    let mut carts = mine.carts.clone();
    while carts.len() > 1 {
        carts.sort_by(|a, b| coordinate_cmp(&a.coordinate, &b.coordinate));
        let mut map: HashMap<Coordinate, usize> = HashMap::new();
        carts.iter().enumerate().for_each(|(idx, cart)| {
            map.insert(cart.coordinate, idx);
        });

        let mut remove_idx: HashSet<usize> = HashSet::new();
        for (i, cart) in carts.iter_mut().enumerate() {
            if remove_idx.contains(&i) {
                continue;
            }
            let coordinate = &cart.coordinate;
            map.remove(&cart.coordinate);
            let elem = &mine.track[coordinate.x][coordinate.y];
            cart.teak(elem)?;

            if let Some(j) = map.get(&cart.coordinate) {
                remove_idx.insert(i);
                remove_idx.insert(*j);
            } else {
                map.insert(cart.coordinate, i);
            }
        }
        carts = carts
            .iter()
            .enumerate()
            .filter(|(idx, _)| !remove_idx.contains(idx))
            .map(|(_, cart)| cart)
            .cloned()
            .collect();
    }
    let cart = carts.first().ok_or("no cart is left")?;
    let coord = cart.coordinate;
    Ok(format!("{},{}", coord.y, coord.x))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example1() -> Result<()> {
        let input = [
            "/->-\\        ",
            "|   |  /----\\",
            "| /-+--+-\\  |",
            "| | |  | v  |",
            "\\-+-/  \\-+--/",
            "  \\------/   ",
        ];
        let mine = parse(&input.join("\n"))?;
        assert_eq!(part1(&mine)?, "7,3");
        Ok(())
    }

    #[test]
    fn example2() -> Result<()> {
        let input = [
            "/>-<\\  ", "|   |  ", "| /<+-\\", "| | | v", "\\>+</ |", "  |   ^", "  \\<->/",
        ];
        let mine = parse(&input.join("\n"))?;
        assert_eq!(part2(&mine)?, "6,4");
        Ok(())
    }
}

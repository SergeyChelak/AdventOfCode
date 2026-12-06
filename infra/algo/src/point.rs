use std::fmt;
use std::ops::{Add, AddAssign, Sub, SubAssign};
use std::str::FromStr;

use super::{Direction, Direction8, checked_ops::CheckedOps};

/// A point of a plane, or the shift from one point to another.
///
/// The `y` axis points down, the way a map is printed: [`Direction::Up`] is towards the smaller `y`.
#[derive(Debug, Default, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct Point2d<T> {
    pub x: T,
    pub y: T,
}

impl<T> Point2d<T> {
    pub const fn new(x: T, y: T) -> Self {
        Self { x, y }
    }
}

impl<T: From<u8>> Point2d<T> {
    pub fn zero() -> Self {
        Self::new(T::from(0), T::from(0))
    }
}

impl<T: Add<Output = T>> Add for Point2d<T> {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y)
    }
}

impl<T: Sub<Output = T>> Sub for Point2d<T> {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y)
    }
}

impl<T: AddAssign> AddAssign for Point2d<T> {
    fn add_assign(&mut self, other: Self) {
        self.x += other.x;
        self.y += other.y;
    }
}

impl<T: SubAssign> SubAssign for Point2d<T> {
    fn sub_assign(&mut self, other: Self) {
        self.x -= other.x;
        self.y -= other.y;
    }
}

impl<T> Point2d<T>
where
    T: Copy + PartialOrd + Add<Output = T> + Sub<Output = T>,
{
    /// The length of the shortest way to another point that goes along the axes only.
    pub fn manhattan_distance(self, other: Self) -> T {
        let span = |a: T, b: T| if a < b { b - a } else { a - b };
        span(self.x, other.x) + span(self.y, other.y)
    }
}

impl<T> Point2d<T>
where
    T: Add<Output = T> + Sub<Output = T> + From<u8>,
{
    /// The neighbouring point in a direction: a [`Direction`](super::Direction) or a [`Direction8`].
    pub fn step(self, direction: impl Into<Direction8>) -> Self {
        let (dx, dy) = direction.into().shift();
        let shifted = |coordinate: T, shift: i8| match shift {
            -1 => coordinate - T::from(1),
            1 => coordinate + T::from(1),
            _ => coordinate,
        };
        Self::new(shifted(self.x, dx), shifted(self.y, dy))
    }

    pub fn up(self) -> Self {
        Self::new(self.x, self.y - T::from(1))
    }

    pub fn down(self) -> Self {
        Self::new(self.x, self.y + T::from(1))
    }

    pub fn left(self) -> Self {
        Self::new(self.x - T::from(1), self.y)
    }

    pub fn right(self) -> Self {
        Self::new(self.x + T::from(1), self.y)
    }
}

impl<T> Point2d<T>
where
    T: CheckedOps + From<u8>,
{
    /// The neighbouring point in a direction, unless its coordinate does not fit the type:
    /// a point with unsigned coordinates has no neighbour beyond zero.
    pub fn checked_step(self, direction: impl Into<Direction8>) -> Option<Self> {
        let (dx, dy) = direction.into().shift();
        let shifted = |coordinate: T, shift: i8| match shift {
            -1 => coordinate.checked_sub(T::from(1)),
            1 => coordinate.checked_add(T::from(1)),
            _ => Some(coordinate),
        };
        Some(Self::new(shifted(self.x, dx)?, shifted(self.y, dy)?))
    }
}

impl<T> Point2d<T>
where
    T: Copy + Add<Output = T> + Sub<Output = T> + From<u8>,
{
    pub fn moved_with_dirs(&self, directions: &[Direction]) -> Self {
        directions
            .iter()
            .fold(*self, |point, direction| point.step(*direction))
    }
}

impl<T> Point2d<T>
where
    T: Copy + CheckedOps + From<u8>,
{
    pub fn safe_moved_with_dirs(&self, directions: &[Direction]) -> Option<Self> {
        directions
            .iter()
            .try_fold(*self, |point, direction| point.checked_step(*direction))
    }
}

/// A point is written as its two coordinates with a comma between them: `3,-4`.
impl<T: FromStr> FromStr for Point2d<T> {
    type Err = ParsePointError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let (x, y) = text.split_once(',').ok_or(ParsePointError::NoComma)?;
        let coordinate = |text: &str| {
            text.trim()
                .parse()
                .map_err(|_| ParsePointError::InvalidCoordinate)
        };
        Ok(Self::new(coordinate(x)?, coordinate(y)?))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParsePointError {
    NoComma,
    InvalidCoordinate,
}

impl fmt::Display for ParsePointError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NoComma => "a point must be two values separated by a comma",
            Self::InvalidCoordinate => "a coordinate of a point is not a number",
        })
    }
}

impl std::error::Error for ParsePointError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checked_step_stops_where_the_type_ends() {
        let corner = Point2d::<u8>::new(0, u8::MAX);
        assert_eq!(
            corner.checked_step(Direction::Up),
            Some(Point2d::new(0, u8::MAX - 1))
        );
        assert_eq!(
            corner.checked_step(Direction::Right),
            Some(Point2d::new(1, u8::MAX))
        );
        assert_eq!(corner.checked_step(Direction::Down), None);
        assert_eq!(corner.checked_step(Direction::Left), None);
        assert_eq!(
            corner.checked_step(Direction8::UpRight),
            Some(Point2d::new(1, u8::MAX - 1))
        );
        assert_eq!(corner.checked_step(Direction8::UpLeft), None);
    }

    #[test]
    fn manhattan_distance_does_not_depend_on_the_order() {
        let a = Point2d::<usize>::new(1, 7);
        let b = Point2d::<usize>::new(4, 2);
        assert_eq!(a.manhattan_distance(b), 8);
        assert_eq!(b.manhattan_distance(a), 8);
        assert_eq!(
            Point2d::new(-3, 2).manhattan_distance(Point2d::new(1, -1)),
            7
        );
    }

    #[test]
    fn point_is_read_from_text() {
        assert_eq!("3, -4".parse(), Ok(Point2d::new(3, -4)));
        assert_eq!("3 4".parse::<Point2d<i32>>(), Err(ParsePointError::NoComma));
        assert_eq!(
            "3,-4".parse::<Point2d<u32>>(),
            Err(ParsePointError::InvalidCoordinate)
        );
    }
}

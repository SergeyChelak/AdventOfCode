use std::fmt;
use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};
use std::str::FromStr;

use num_traits::{CheckedAdd, CheckedSub, One, Zero};

use super::Direction8;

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

impl<T: Zero> Point2d<T> {
    pub fn zero() -> Self {
        Self::new(T::zero(), T::zero())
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

/// The opposite shift, or the point mirrored in the origin: `-point`.
impl<T: Neg<Output = T>> Neg for Point2d<T> {
    type Output = Self;

    fn neg(self) -> Self {
        Self::new(-self.x, -self.y)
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

/// Every coordinate is multiplied by the number: `point * 2`.
impl<T: Copy + Mul<Output = T>> Mul<T> for Point2d<T> {
    type Output = Self;

    fn mul(self, number: T) -> Self {
        Self::new(self.x * number, self.y * number)
    }
}

/// Every coordinate is divided by the number the way its type divides: `(a + b) / 2` is the middle
/// between two points, with whole coordinates rounded towards zero.
impl<T: Copy + Div<Output = T>> Div<T> for Point2d<T> {
    type Output = Self;

    fn div(self, number: T) -> Self {
        Self::new(self.x / number, self.y / number)
    }
}

impl<T: Copy + MulAssign> MulAssign<T> for Point2d<T> {
    fn mul_assign(&mut self, number: T) {
        self.x *= number;
        self.y *= number;
    }
}

impl<T: Copy + DivAssign> DivAssign<T> for Point2d<T> {
    fn div_assign(&mut self, number: T) {
        self.x /= number;
        self.y /= number;
    }
}

macro_rules! number_times_point {
    ($($number:ty)*) => {$(
        /// A number of a built-in type may stand first as well: `2 * point`.
        impl Mul<Point2d<$number>> for $number {
            type Output = Point2d<$number>;

            fn mul(self, point: Point2d<$number>) -> Point2d<$number> {
                point * self
            }
        }
    )*};
}

number_times_point!(i8 i16 i32 i64 i128 isize u8 u16 u32 u64 u128 usize f32 f64);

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
    T: Add<Output = T> + Sub<Output = T> + One,
{
    /// The neighbouring point in a direction: a [`Direction`](super::Direction) or a [`Direction8`].
    pub fn step(self, direction: impl Into<Direction8>) -> Self {
        let (dx, dy) = direction.into().shift();
        let shifted = |coordinate: T, shift: i8| match shift {
            -1 => coordinate - T::one(),
            1 => coordinate + T::one(),
            _ => coordinate,
        };
        Self::new(shifted(self.x, dx), shifted(self.y, dy))
    }

    pub fn up(self) -> Self {
        Self::new(self.x, self.y - T::one())
    }

    pub fn down(self) -> Self {
        Self::new(self.x, self.y + T::one())
    }

    pub fn left(self) -> Self {
        Self::new(self.x - T::one(), self.y)
    }

    pub fn right(self) -> Self {
        Self::new(self.x + T::one(), self.y)
    }
}

impl<T> Point2d<T>
where
    T: CheckedAdd + CheckedSub + One,
{
    /// The neighbouring point in a direction, unless its coordinate does not fit the type:
    /// a point with unsigned coordinates has no neighbour beyond zero.
    pub fn checked_step(self, direction: impl Into<Direction8>) -> Option<Self> {
        let (dx, dy) = direction.into().shift();
        let shifted = |coordinate: T, shift: i8| match shift {
            -1 => coordinate.checked_sub(&T::one()),
            1 => coordinate.checked_add(&T::one()),
            _ => Some(coordinate),
        };
        Some(Self::new(shifted(self.x, dx)?, shifted(self.y, dy)?))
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
    use crate::Direction;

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
    fn point_is_multiplied_and_divided_by_a_number() {
        let point = Point2d::<i64>::new(6, -9);
        assert_eq!(point * 2, Point2d::new(12, -18));
        assert_eq!(2 * point, Point2d::new(12, -18));
        assert_eq!(point / 3, Point2d::new(2, -3));
        assert_eq!(0.5 * Point2d::new(3.0, -1.0), Point2d::new(1.5, -0.5));
        assert_eq!(3 * Point2d::<usize>::new(1, 2), Point2d::new(3, 6));
    }

    #[test]
    fn point_is_scaled_in_place() {
        let mut point = Point2d::new(6, -9);
        point *= 2;
        assert_eq!(point, Point2d::new(12, -18));
        point /= 6;
        assert_eq!(point, Point2d::new(2, -3));
    }

    #[test]
    fn middle_and_reflection_are_written_as_formulas() {
        let a = Point2d::<i32>::new(2, 10);
        let b = Point2d::<i32>::new(8, -4);
        let middle = (a + b) / 2;
        assert_eq!(middle, Point2d::new(5, 3));
        assert_eq!(2 * middle - a, b);
    }

    #[test]
    fn minus_turns_a_point_into_the_opposite_one() {
        let point = Point2d::new(3, -4);
        assert_eq!(-point, Point2d::new(-3, 4));
        assert_eq!(point + -point, Point2d::zero());
        assert_eq!(-Point2d::new(1.5, 0.0), Point2d::new(-1.5, 0.0));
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

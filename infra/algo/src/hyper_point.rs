use std::fmt;
use std::iter::Sum;
use std::ops::{Add, AddAssign, Div, Mul, Neg, Sub, SubAssign};
use std::str::FromStr;

use num_traits::Zero;

/// A point of a space with `N` dimensions, or the shift from one such point to another.
///
/// The number of dimensions is a part of the type: points of different spaces cannot be mixed up.
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct HyperPoint<T, const N: usize>(pub [T; N]);

impl<T, const N: usize> From<[T; N]> for HyperPoint<T, N> {
    fn from(coordinates: [T; N]) -> Self {
        Self(coordinates)
    }
}

/// A point is made of a vector that has exactly `N` coordinates; another vector is given back.
impl<T, const N: usize> TryFrom<Vec<T>> for HyperPoint<T, N> {
    type Error = Vec<T>;

    fn try_from(coordinates: Vec<T>) -> Result<Self, Self::Error> {
        coordinates.try_into().map(Self)
    }
}

impl<T: Zero, const N: usize> HyperPoint<T, N> {
    pub fn zero() -> Self {
        Self(std::array::from_fn(|_| T::zero()))
    }
}

/// The coordinates of a space with three dimensions have their usual names.
impl<T: Copy> HyperPoint<T, 3> {
    pub fn x(self) -> T {
        self.0[0]
    }

    pub fn y(self) -> T {
        self.0[1]
    }

    pub fn z(self) -> T {
        self.0[2]
    }
}

impl<T: Copy + Add<Output = T>, const N: usize> Add for HyperPoint<T, N> {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self(std::array::from_fn(|axis| self.0[axis] + other.0[axis]))
    }
}

impl<T: Copy + Sub<Output = T>, const N: usize> Sub for HyperPoint<T, N> {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self(std::array::from_fn(|axis| self.0[axis] - other.0[axis]))
    }
}

impl<T: AddAssign, const N: usize> AddAssign for HyperPoint<T, N> {
    fn add_assign(&mut self, other: Self) {
        for (coordinate, shift) in self.0.iter_mut().zip(other.0) {
            *coordinate += shift;
        }
    }
}

impl<T: SubAssign, const N: usize> SubAssign for HyperPoint<T, N> {
    fn sub_assign(&mut self, other: Self) {
        for (coordinate, shift) in self.0.iter_mut().zip(other.0) {
            *coordinate -= shift;
        }
    }
}

/// The opposite shift, or the point mirrored in the origin: `-point`.
impl<T: Neg<Output = T>, const N: usize> Neg for HyperPoint<T, N> {
    type Output = Self;

    fn neg(self) -> Self {
        Self(self.0.map(|coordinate| -coordinate))
    }
}

/// Every coordinate is multiplied by the number: `point * 2`.
impl<T: Copy + Mul<Output = T>, const N: usize> Mul<T> for HyperPoint<T, N> {
    type Output = Self;

    fn mul(self, number: T) -> Self {
        Self(self.0.map(|coordinate| coordinate * number))
    }
}

/// Every coordinate is divided by the number the way its type divides: `(a + b) / 2` is the middle
/// between two points, with whole coordinates rounded towards zero.
impl<T: Copy + Div<Output = T>, const N: usize> Div<T> for HyperPoint<T, N> {
    type Output = Self;

    fn div(self, number: T) -> Self {
        Self(self.0.map(|coordinate| coordinate / number))
    }
}

macro_rules! number_times_point {
    ($($number:ty)*) => {$(
        /// A number of a built-in type may stand first as well: `2 * point`.
        impl<const N: usize> Mul<HyperPoint<$number, N>> for $number {
            type Output = HyperPoint<$number, N>;

            fn mul(self, point: HyperPoint<$number, N>) -> HyperPoint<$number, N> {
                point * self
            }
        }
    )*};
}

number_times_point!(i8 i16 i32 i64 i128 isize u8 u16 u32 u64 u128 usize f32 f64);

impl<T, const N: usize> HyperPoint<T, N>
where
    T: Copy + PartialOrd + Sub<Output = T> + Sum,
{
    /// The length of the shortest way to another point that goes along the axes only.
    pub fn manhattan_distance(self, other: Self) -> T {
        let span = |a: T, b: T| if a < b { b - a } else { a - b };
        (0..N).map(|axis| span(self.0[axis], other.0[axis])).sum()
    }
}

impl<T: Copy + Mul<Output = T> + Sum, const N: usize> HyperPoint<T, N> {
    /// The dot product of two shifts: the sum of the products of their coordinates, axis by axis.
    /// It is zero for shifts at a right angle to each other.
    pub fn dot(self, other: Self) -> T {
        (0..N).map(|axis| self.0[axis] * other.0[axis]).sum()
    }
}

impl<T: Copy + Mul<Output = T> + Sub<Output = T>> HyperPoint<T, 3> {
    /// The cross product of two shifts of a space with three dimensions: a shift at a right angle
    /// to both. Swapping the two gives the opposite shift.
    pub fn cross(self, other: Self) -> Self {
        let [ax, ay, az] = self.0;
        let [bx, by, bz] = other.0;
        Self([ay * bz - az * by, az * bx - ax * bz, ax * by - ay * bx])
    }
}

/// A point is written as its coordinates with commas between them: `3,-4,5`.
impl<T: FromStr, const N: usize> FromStr for HyperPoint<T, N> {
    type Err = ParseHyperPointError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let coordinate = |text: &str| {
            text.trim()
                .parse()
                .map_err(|_| ParseHyperPointError::InvalidCoordinate)
        };
        let coordinates = text
            .split(',')
            .map(coordinate)
            .collect::<Result<Vec<T>, _>>()?;
        let found = coordinates.len();
        Self::try_from(coordinates)
            .map_err(|_| ParseHyperPointError::WrongDimension { expected: N, found })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseHyperPointError {
    /// The text has another number of coordinates than the point has dimensions.
    WrongDimension {
        expected: usize,
        found: usize,
    },
    InvalidCoordinate,
}

impl fmt::Display for ParseHyperPointError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WrongDimension { expected, found } => {
                write!(
                    f,
                    "a point must have {expected} coordinates, there are {found}"
                )
            }
            Self::InvalidCoordinate => f.write_str("a coordinate of a point is not a number"),
        }
    }
}

impl std::error::Error for ParseHyperPointError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn points_are_added_and_subtracted_by_coordinates() {
        let point = HyperPoint([1, -2, 3]);
        let shift = HyperPoint([10, 20, 30]);
        assert_eq!(point + shift, HyperPoint([11, 18, 33]));
        assert_eq!(point + shift - shift, point);
    }

    #[test]
    fn point_is_multiplied_and_divided_by_a_number() {
        let point = HyperPoint::<i64, 3>([6, -9, 12]);
        assert_eq!(point * 2, HyperPoint([12, -18, 24]));
        assert_eq!(2 * point, HyperPoint([12, -18, 24]));
        assert_eq!(point / 3, HyperPoint([2, -3, 4]));
        assert_eq!(0.5 * HyperPoint([3.0, -1.0]), HyperPoint([1.5, -0.5]));
    }

    #[test]
    fn middle_and_reflection_are_written_as_formulas() {
        let a = HyperPoint::<i32, 3>([2, 10, 0]);
        let b = HyperPoint::<i32, 3>([8, -4, 6]);
        let middle = (a + b) / 2;
        assert_eq!(middle, HyperPoint([5, 3, 3]));
        assert_eq!(2 * middle - a, b);
    }

    #[test]
    fn minus_turns_a_point_into_the_opposite_one() {
        let point = HyperPoint([3, -4, 0]);
        assert_eq!(-point, HyperPoint([-3, 4, 0]));
        assert_eq!(point + -point, HyperPoint([0, 0, 0]));
    }

    #[test]
    fn point_is_shifted_in_place() {
        let mut point = HyperPoint([1, -2, 3]);
        point += HyperPoint([10, 20, 30]);
        assert_eq!(point, HyperPoint([11, 18, 33]));
        point -= HyperPoint([1, 8, 3]);
        assert_eq!(point, HyperPoint([10, 10, 30]));
    }

    #[test]
    fn zero_has_zero_for_every_coordinate() {
        assert_eq!(HyperPoint::<i32, 3>::zero(), HyperPoint([0, 0, 0]));
        assert_eq!(HyperPoint::<f64, 2>::zero(), HyperPoint([0.0, 0.0]));
        let point = HyperPoint([3, -4, 5, 0]);
        assert_eq!(point + HyperPoint::zero(), point);
    }

    #[test]
    fn manhattan_distance_does_not_depend_on_the_order() {
        let a = HyperPoint::<usize, 3>([1, 7, 0]);
        let b = HyperPoint::<usize, 3>([4, 2, 5]);
        assert_eq!(a.manhattan_distance(b), 13);
        assert_eq!(b.manhattan_distance(a), 13);
        assert_eq!(
            HyperPoint([-3, 2, 0, 1]).manhattan_distance(HyperPoint([1, -1, 0, -1])),
            9
        );
    }

    #[test]
    fn manhattan_distance_from_zero_adds_up_the_sizes_of_coordinates() {
        let point = HyperPoint([3, -4, 5]);
        assert_eq!(point.manhattan_distance(HyperPoint::zero()), 12);
    }

    #[test]
    fn coordinates_of_a_space_with_three_dimensions_have_names() {
        let point = HyperPoint([3, -4, 5]);
        assert_eq!((point.x(), point.y(), point.z()), (3, -4, 5));
    }

    #[test]
    fn dot_product_is_zero_for_shifts_at_a_right_angle() {
        assert_eq!(HyperPoint([1, 2, 3]).dot(HyperPoint([4, -5, 6])), 12);
        assert_eq!(HyperPoint([2, 1]).dot(HyperPoint([-1, 2])), 0);
        assert_eq!(HyperPoint([0.5, 2.0]).dot(HyperPoint([4.0, 0.25])), 2.5);
    }

    #[test]
    fn cross_product_is_at_a_right_angle_to_both_shifts() {
        let a = HyperPoint([1, 2, 3]);
        let b = HyperPoint([4, -5, 6]);
        let product = a.cross(b);
        assert_eq!(product, HyperPoint([27, 6, -13]));
        assert_eq!(product.dot(a), 0);
        assert_eq!(product.dot(b), 0);
        assert_eq!(b.cross(a), -product);
        assert_eq!(
            HyperPoint([1, 0, 0]).cross(HyperPoint([0, 1, 0])),
            HyperPoint([0, 0, 1])
        );
    }

    #[test]
    fn text_must_have_as_many_coordinates_as_the_point() {
        assert_eq!(" 3, -4,5".parse(), Ok(HyperPoint([3, -4, 5])));
        assert_eq!(
            "3,-4".parse::<HyperPoint<i32, 3>>(),
            Err(ParseHyperPointError::WrongDimension {
                expected: 3,
                found: 2
            })
        );
        assert_eq!(
            "3,x,5".parse::<HyperPoint<i32, 3>>(),
            Err(ParseHyperPointError::InvalidCoordinate)
        );
    }

    #[test]
    fn vector_of_another_length_is_given_back() {
        assert_eq!(HyperPoint::try_from(vec![1, 2]), Ok(HyperPoint([1, 2])));
        assert_eq!(HyperPoint::<i32, 3>::try_from(vec![1, 2]), Err(vec![1, 2]));
    }
}

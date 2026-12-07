use std::fmt;
use std::ops::{Add, Sub};
use std::str::FromStr;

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

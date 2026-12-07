use std::fmt;
use std::ops::Sub;
use std::str::FromStr;

use num_traits::{One, Zero};

/// A closed interval: both `start` and `end` belong to it.
///
/// An interval whose `start` is greater than its `end` holds no values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Interval<T> {
    pub start: T,
    pub end: T,
}

impl<T> Interval<T> {
    pub const fn new(start: T, end: T) -> Self {
        Self { start, end }
    }
}

impl<T: PartialOrd> Interval<T> {
    /// The interval from the lesser of two values to the greater one.
    pub fn between(a: T, b: T) -> Self {
        if a <= b {
            Self::new(a, b)
        } else {
            Self::new(b, a)
        }
    }

    pub fn is_empty(&self) -> bool {
        self.start > self.end
    }

    pub fn contains(&self, value: &T) -> bool {
        self.start <= *value && *value <= self.end
    }

    /// Whether the two intervals have a value in common.
    pub fn intersects(&self, other: &Self) -> bool {
        !self.is_empty() && !other.is_empty() && self.start <= other.end && other.start <= self.end
    }
}

impl<T: Ord> Interval<T> {
    /// The values that belong to both intervals, if there are any.
    pub fn intersection(self, other: Self) -> Option<Self> {
        let common = Self::new(self.start.max(other.start), self.end.min(other.end));
        (!common.is_empty()).then_some(common)
    }

    /// One interval that covers both, if they have a value in common.
    pub fn union(self, other: Self) -> Option<Self> {
        self.intersects(&other)
            .then(|| Self::new(self.start.min(other.start), self.end.max(other.end)))
    }
}

impl<T> Interval<T>
where
    T: Copy + PartialOrd + Sub<Output = T> + Zero + One,
{
    /// How many whole numbers the interval holds.
    pub fn len(&self) -> T {
        if self.is_empty() {
            T::zero()
        } else {
            self.end - self.start + T::one()
        }
    }
}

impl<T: FromStr> Interval<T> {
    /// Reads an interval written as its two bounds with a delimiter between them, like `2-8` or `-5..12`.
    pub fn parse(text: &str, delimiter: &str) -> Result<Self, ParseIntervalError> {
        let (start, end) = text
            .split_once(delimiter)
            .ok_or(ParseIntervalError::NoDelimiter)?;
        let bound = |text: &str| text.parse().map_err(|_| ParseIntervalError::InvalidBound);
        Ok(Self::new(bound(start)?, bound(end)?))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseIntervalError {
    NoDelimiter,
    InvalidBound,
}

impl fmt::Display for ParseIntervalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NoDelimiter => "an interval must be two values with a delimiter between them",
            Self::InvalidBound => "a bound of an interval is not a number",
        })
    }
}

impl std::error::Error for ParseIntervalError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn intersection_is_the_common_part() {
        let interval = Interval::new(2, 6);
        assert_eq!(
            interval.intersection(Interval::new(4, 9)),
            Some(Interval::new(4, 6))
        );
        assert_eq!(
            interval.intersection(Interval::new(3, 4)),
            Some(Interval::new(3, 4))
        );
        assert_eq!(
            interval.intersection(Interval::new(6, 8)),
            Some(Interval::new(6, 6))
        );
        assert_eq!(interval.intersection(Interval::new(7, 8)), None);
    }

    #[test]
    fn union_needs_a_common_value() {
        let interval = Interval::new(2, 6);
        assert_eq!(
            interval.union(Interval::new(6, 9)),
            Some(Interval::new(2, 9))
        );
        assert_eq!(interval.union(Interval::new(0, 1)), None);
    }

    #[test]
    fn empty_interval_has_nothing_in_common_with_others() {
        let empty = Interval::new(5, 3);
        assert!(!empty.intersects(&Interval::new(0, 9)));
        assert_eq!(empty.union(Interval::new(0, 9)), None);
        assert_eq!(empty.len(), 0);
    }

    #[test]
    fn len_counts_both_bounds() {
        assert_eq!(Interval::new(-2, 2).len(), 5);
        assert_eq!(Interval::new(7u8, 7).len(), 1);
    }

    #[test]
    fn interval_is_read_from_text() {
        assert_eq!(Interval::parse("-5..12", ".."), Ok(Interval::new(-5, 12)));
        assert_eq!(
            Interval::<u32>::parse("2-8", ".."),
            Err(ParseIntervalError::NoDelimiter)
        );
        assert_eq!(
            Interval::<u32>::parse("2-x", "-"),
            Err(ParseIntervalError::InvalidBound)
        );
    }
}

use std::ops::{Add, Sub};

use num_traits::One;

use super::Point2d;

/// The smallest rectangle with sides along the axes that holds a set of points: `low` is its corner
/// with the smallest coordinates and `high` the one with the largest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bounds<T> {
    pub low: Point2d<T>,
    pub high: Point2d<T>,
}

impl<T: Copy + Ord> Bounds<T> {
    /// The bounds of the points, or `None` if there are no points.
    pub fn enclosing<'a>(points: impl IntoIterator<Item = &'a Point2d<T>>) -> Option<Self>
    where
        T: 'a,
    {
        let mut points = points.into_iter();
        let first = *points.next()?;
        let single = Self {
            low: first,
            high: first,
        };
        Some(points.fold(single, |bounds, point| Self {
            low: Point2d::new(bounds.low.x.min(point.x), bounds.low.y.min(point.y)),
            high: Point2d::new(bounds.high.x.max(point.x), bounds.high.y.max(point.y)),
        }))
    }
}

impl<T: Copy + Sub<Output = T>> Bounds<T> {
    /// The place of a point inside the bounds: its coordinates counted from the corner `low`.
    pub fn relative(&self, point: Point2d<T>) -> Point2d<T> {
        point - self.low
    }
}

impl<T: Copy + Add<Output = T> + Sub<Output = T> + One> Bounds<T> {
    /// The number of columns: how many whole `x` the bounds hold.
    pub fn width(&self) -> T {
        self.high.x - self.low.x + T::one()
    }

    /// The number of rows: how many whole `y` the bounds hold.
    pub fn height(&self) -> T {
        self.high.y - self.low.y + T::one()
    }
}

impl<T: Copy + Sub<Output = T>> Bounds<T> {
    pub fn size(&self) -> Point2d<T> {
        self.high - self.low
    }
}

pub fn bounds<'a, T, I>(points: I) -> Option<Bounds<T>>
where
    T: Ord + Copy + 'a,
    I: IntoIterator<Item = &'a Point2d<T>>,
{
    let mut iter = points.into_iter();
    let first = iter.next()?;
    let init = Bounds {
        low: Point2d {
            x: first.x,
            y: first.y,
        },
        high: Point2d {
            x: first.x,
            y: first.y,
        },
    };
    Some(iter.fold(init, |b, p| Bounds {
        low: Point2d {
            x: b.low.x.min(p.x),
            y: b.low.y.min(p.y),
        },
        high: Point2d {
            x: b.high.x.max(p.x),
            y: b.high.y.max(p.y),
        },
    }))
}

pub fn normalize_with_bounds<T>(points: &[Point2d<T>], bounds: &Bounds<T>) -> Vec<Point2d<T>>
where
    T: Copy + Sub<Output = T>,
{
    let a = bounds.low;
    points.iter().map(|p| *p - a).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounds_enclose_all_the_points() {
        let points = [Point2d::new(3, -2), Point2d::new(-1, 4), Point2d::new(0, 0)];
        let bounds = Bounds::enclosing(&points).unwrap();
        assert_eq!(bounds.low, Point2d::new(-1, -2));
        assert_eq!(bounds.high, Point2d::new(3, 4));
        assert_eq!((bounds.width(), bounds.height()), (5, 7));
        assert_eq!(bounds.relative(points[0]), Point2d::new(4, 0));
        assert_eq!(Bounds::<i32>::enclosing(&[]), None);
    }

    #[test]
    fn bounds_of_one_point_hold_one_cell() {
        let bounds = Bounds::enclosing(&[Point2d::new(7u8, 9)]).unwrap();
        assert_eq!((bounds.width(), bounds.height()), (1, 1));
    }
}

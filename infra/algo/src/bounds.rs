use std::ops::Sub;

use super::Point2d;

#[derive(Debug)]
pub struct Bounds<T> {
    pub low: Point2d<T>,
    pub high: Point2d<T>,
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

use std::fmt;
use std::marker::PhantomData;
use std::ops::{Index, IndexMut};
use std::str::FromStr;

use super::{Direction, Direction8, Point2d};

/// A number that can be a coordinate of a [`Grid`]: any integer type.
pub trait Coordinate: Copy + TryFrom<usize> + TryInto<usize> {}

impl<C: Copy + TryFrom<usize> + TryInto<usize>> Coordinate for C {}

/// A rectangular map of cells. A cell is addressed by a point: `x` is its column and `y` is its row,
/// both counted from zero, so [`Direction::Up`] leads to the row above.
///
/// The type of the coordinates, `C`, is chosen by the user of the grid. Any point that is not on the
/// grid, a negative one included, simply has no cell: [`Grid::get`] returns `None` for it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Grid<T, C = i32> {
    cells: Vec<T>,
    width: usize,
    height: usize,
    coordinate: PhantomData<C>,
}

impl<T, C: Coordinate> Grid<T, C> {
    /// Builds a grid from its rows, the first row being the top one.
    pub fn from_rows<Rows, Row>(rows: Rows) -> Result<Self, GridError>
    where
        Rows: IntoIterator<Item = Row>,
        Row: IntoIterator<Item = T>,
    {
        let mut cells = Vec::new();
        let mut width = 0;
        let mut height = 0;
        for row in rows {
            let before = cells.len();
            cells.extend(row);
            let length = cells.len() - before;
            if height == 0 {
                width = length;
            } else if length != width {
                return Err(GridError::UnevenRow { row: height });
            }
            height += 1;
        }
        Self::with_cells(cells, width, height)
    }

    /// Builds a grid of the given size, asking for the cell of every point.
    pub fn from_fn(
        width: C,
        height: C,
        mut cell: impl FnMut(Point2d<C>) -> T,
    ) -> Result<Self, GridError> {
        let length = |size: C| size.try_into().map_err(|_| GridError::NegativeSize);
        let (width, height) = (length(width)?, length(height)?);
        let count = width.checked_mul(height).ok_or(GridError::TooLarge)?;
        let grid = Grid::<(), C>::with_cells(vec![(); count], width, height)?;
        Ok(grid.map_with_points(|point, ()| cell(point)))
    }

    /// Builds a grid of the given size with the same value in every cell.
    pub fn filled(width: C, height: C, value: T) -> Result<Self, GridError>
    where
        T: Clone,
    {
        Self::from_fn(width, height, |_| value.clone())
    }

    fn with_cells(cells: Vec<T>, width: usize, height: usize) -> Result<Self, GridError> {
        if C::try_from(width).is_err() || C::try_from(height).is_err() {
            return Err(GridError::TooLarge);
        }
        Ok(Self {
            cells,
            width,
            height,
            coordinate: PhantomData,
        })
    }

    pub fn width(&self) -> C {
        coordinate(self.width)
    }

    pub fn height(&self) -> C {
        coordinate(self.height)
    }

    /// The number of cells.
    pub fn len(&self) -> usize {
        self.cells.len()
    }

    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }

    pub fn contains(&self, point: Point2d<C>) -> bool {
        self.index_of(point).is_some()
    }

    pub fn get(&self, point: Point2d<C>) -> Option<&T> {
        self.index_of(point).map(|index| &self.cells[index])
    }

    pub fn get_mut(&mut self, point: Point2d<C>) -> Option<&mut T> {
        self.index_of(point).map(|index| &mut self.cells[index])
    }

    /// The points of the grid, row by row.
    pub fn points(&self) -> impl Iterator<Item = Point2d<C>> + use<T, C> {
        let (width, height) = (self.width, self.height);
        (0..height).flat_map(move |y| (0..width).map(move |x| point(x, y)))
    }

    /// The cells of the grid, row by row.
    pub fn cells(&self) -> impl Iterator<Item = &T> {
        self.cells.iter()
    }

    /// The cells of the grid with their points, row by row.
    pub fn iter(&self) -> impl Iterator<Item = (Point2d<C>, &T)> {
        self.points().zip(&self.cells)
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = (Point2d<C>, &mut T)> {
        self.points().zip(&mut self.cells)
    }

    /// The rows of the grid from the top one down.
    pub fn rows(&self) -> impl Iterator<Item = &[T]> {
        // `chunks` does not take a zero size, and a grid without columns has no cells to give anyway
        self.cells.chunks(self.width.max(1)).take(self.height)
    }

    /// The cells of a row from left to right.
    pub fn row(&self, y: C) -> Option<&[T]> {
        let y = y.try_into().ok()?;
        (y < self.height).then(|| &self.cells[y * self.width..(y + 1) * self.width])
    }

    /// The point of the first cell, row by row, that satisfies the predicate.
    pub fn position(&self, predicate: impl FnMut(&T) -> bool) -> Option<Point2d<C>> {
        let index = self.cells.iter().position(predicate)?;
        Some(point(index % self.width, index / self.width))
    }

    /// The points of all the cells that satisfy the predicate, row by row.
    pub fn positions(
        &self,
        mut predicate: impl FnMut(&T) -> bool,
    ) -> impl Iterator<Item = Point2d<C>> {
        let matches = self.iter().filter(move |(_, cell)| predicate(cell));
        matches.map(|(point, _)| point)
    }

    /// The cell next to a cell of the grid in a direction, a [`Direction`] or a [`Direction8`],
    /// if the grid does not end there.
    pub fn neighbor(
        &self,
        point: Point2d<C>,
        direction: impl Into<Direction8>,
    ) -> Option<(Point2d<C>, &T)> {
        let (dx, dy) = direction.into().shift();
        let x = point.x.try_into().ok()?.checked_add_signed(dx.into())?;
        let y = point.y.try_into().ok()?.checked_add_signed(dy.into())?;
        self.index_of_cell(x, y)
            .map(|index| (self::point(x, y), &self.cells[index]))
    }

    /// The cells that share a side with a cell of the grid, in the order of [`Direction::ALL`].
    pub fn neighbors(&self, point: Point2d<C>) -> impl Iterator<Item = (Point2d<C>, &T)> {
        Direction::ALL
            .into_iter()
            .filter_map(move |direction| self.neighbor(point, direction))
    }

    /// The cells in a direction from a cell of the grid, the nearest one first, up to the edge of the grid.
    pub fn ray(
        &self,
        from: Point2d<C>,
        direction: impl Into<Direction8>,
    ) -> impl Iterator<Item = (Point2d<C>, &T)> {
        let direction = direction.into();
        let next = move |from| self.neighbor(from, direction);
        std::iter::successors(next(from), move |(point, _)| next(*point))
    }

    /// The cells that share a side or a corner with a cell of the grid, in the order of [`Direction8::ALL`].
    pub fn neighbors_with_diagonals(
        &self,
        point: Point2d<C>,
    ) -> impl Iterator<Item = (Point2d<C>, &T)> {
        Direction8::ALL
            .into_iter()
            .filter_map(move |direction| self.neighbor(point, direction))
    }

    /// A grid of the same size whose cells are made from the cells of this one.
    pub fn map<U>(self, mut cell: impl FnMut(T) -> U) -> Grid<U, C> {
        self.map_with_points(|_, value| cell(value))
    }

    /// Like [`Grid::map`], for a conversion that can fail: stops at the first cell that could not be converted.
    pub fn try_map<U, E>(self, cell: impl FnMut(T) -> Result<U, E>) -> Result<Grid<U, C>, E> {
        let Self {
            cells,
            width,
            height,
            coordinate,
        } = self;
        let cells = cells.into_iter().map(cell).collect::<Result<_, E>>()?;
        Ok(Grid {
            cells,
            width,
            height,
            coordinate,
        })
    }

    /// A copy mirrored left to right: the cells of every row go in the reverse order.
    pub fn flipped_horizontally(&self) -> Self
    where
        T: Clone,
    {
        self.rearranged(self.width, self.height, |x, y| (self.width - 1 - x, y))
    }

    /// A copy mirrored top to bottom: the rows go in the reverse order.
    pub fn flipped_vertically(&self) -> Self
    where
        T: Clone,
    {
        self.rearranged(self.width, self.height, |x, y| (x, self.height - 1 - y))
    }

    /// A copy whose rows are the columns of this grid.
    pub fn transposed(&self) -> Self
    where
        T: Clone,
    {
        self.rearranged(self.height, self.width, |x, y| (y, x))
    }

    /// A grid of the given size made of copies of the cells of this one: its cell in column `x` of
    /// row `y` is the cell this grid has at `source(x, y)`.
    fn rearranged(
        &self,
        width: usize,
        height: usize,
        source: impl Fn(usize, usize) -> (usize, usize),
    ) -> Self
    where
        T: Clone,
    {
        let cells = (0..height)
            .flat_map(|y| (0..width).map(move |x| (x, y)))
            .map(|(x, y)| {
                let (x, y) = source(x, y);
                self.cells[y * self.width + x].clone()
            })
            .collect();
        Self {
            cells,
            width,
            height,
            coordinate: PhantomData,
        }
    }

    fn map_with_points<U>(self, mut cell: impl FnMut(Point2d<C>, T) -> U) -> Grid<U, C> {
        let points = self.points();
        let Self {
            cells,
            width,
            height,
            coordinate,
        } = self;
        let cells = points
            .zip(cells)
            .map(|(point, value)| cell(point, value))
            .collect();
        Grid {
            cells,
            width,
            height,
            coordinate,
        }
    }

    fn index_of(&self, point: Point2d<C>) -> Option<usize> {
        self.index_of_cell(point.x.try_into().ok()?, point.y.try_into().ok()?)
    }

    fn index_of_cell(&self, x: usize, y: usize) -> Option<usize> {
        (x < self.width && y < self.height).then(|| y * self.width + x)
    }
}

fn point<C: Coordinate>(x: usize, y: usize) -> Point2d<C> {
    Point2d::new(coordinate(x), coordinate(y))
}

fn coordinate<C: Coordinate>(index: usize) -> C {
    C::try_from(index)
        .unwrap_or_else(|_| unreachable!("a grid is never larger than its coordinate type allows"))
}

/// The cell of a point; panics if the point is not on the grid, the way a slice does for an index.
impl<T, C: Coordinate> Index<Point2d<C>> for Grid<T, C> {
    type Output = T;

    fn index(&self, point: Point2d<C>) -> &T {
        self.get(point).expect("the point is not on the grid")
    }
}

impl<T, C: Coordinate> IndexMut<Point2d<C>> for Grid<T, C> {
    fn index_mut(&mut self, point: Point2d<C>) -> &mut T {
        self.get_mut(point).expect("the point is not on the grid")
    }
}

/// A grid of characters is written as lines of text of the same length.
impl<C: Coordinate> FromStr for Grid<char, C> {
    type Err = GridError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::from_rows(text.lines().map(str::chars))
    }
}

/// Writes the cells one after another, a line per row.
impl<T: fmt::Display, C: Coordinate> fmt::Display for Grid<T, C> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (index, row) in self.rows().enumerate() {
            if index > 0 {
                writeln!(f)?;
            }
            row.iter().try_for_each(|cell| cell.fmt(f))?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GridError {
    /// A row, counted from zero, is not as long as the first one.
    UnevenRow { row: usize },
    /// The grid has more columns or rows than its coordinate type can number.
    TooLarge,
    /// A grid was asked to have a negative number of columns or rows.
    NegativeSize,
}

impl fmt::Display for GridError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnevenRow { row } => {
                write!(
                    f,
                    "row {} of a grid is not as long as the first row",
                    row + 1
                )
            }
            Self::TooLarge => f.write_str("a grid is too large for the type of its coordinates"),
            Self::NegativeSize => f.write_str("a grid cannot have a negative size"),
        }
    }
}

impl std::error::Error for GridError {}

#[cfg(test)]
mod tests {
    use super::*;

    const MAP: &str = "abc\ndef";

    #[test]
    fn grid_is_read_from_text() {
        let grid: Grid<char> = MAP.parse().unwrap();
        assert_eq!((grid.width(), grid.height()), (3, 2));
        assert_eq!(grid.get(Point2d::new(2, 0)), Some(&'c'));
        assert_eq!(grid.get(Point2d::new(0, 1)), Some(&'d'));
        assert_eq!(grid.row(1), Some(&['d', 'e', 'f'][..]));
        assert_eq!(grid.row(2), None);
        assert_eq!(grid.to_string(), MAP);
    }

    #[test]
    fn uneven_rows_are_rejected() {
        assert_eq!(
            "abc\nde\nfgh".parse::<Grid<char>>(),
            Err(GridError::UnevenRow { row: 1 })
        );
    }

    #[test]
    fn grid_must_fit_its_coordinates() {
        let wide = "#".repeat(200);
        assert_eq!(wide.parse::<Grid<char, i8>>(), Err(GridError::TooLarge));
        assert!(wide.parse::<Grid<char, u8>>().is_ok());
    }

    #[test]
    fn points_outside_have_no_cells() {
        let grid: Grid<char> = MAP.parse().unwrap();
        assert_eq!(grid.get(Point2d::new(-1, 0)), None);
        assert_eq!(grid.get(Point2d::new(3, 0)), None);
        assert_eq!(grid.get(Point2d::new(0, 2)), None);
    }

    #[test]
    fn neighbors_stay_on_the_grid() {
        let grid: Grid<char, usize> = MAP.parse().unwrap();
        let cells = |neighbors: Vec<(Point2d<usize>, &char)>| -> String {
            neighbors.into_iter().map(|(_, cell)| *cell).collect()
        };
        let corner = Point2d::new(0, 0);
        assert_eq!(cells(grid.neighbors(corner).collect()), "db");
        assert_eq!(
            cells(grid.neighbors_with_diagonals(corner).collect()),
            "bed"
        );
        assert_eq!(cells(grid.neighbors(Point2d::new(1, 1)).collect()), "bdf");
        assert_eq!(grid.neighbor(corner, Direction::Up), None);
        assert_eq!(
            grid.neighbor(corner, Direction::Right),
            Some((Point2d::new(1, 0), &'b'))
        );
    }

    #[test]
    fn ray_runs_to_the_edge() {
        let grid: Grid<char, usize> = MAP.parse().unwrap();
        let cells = |from, direction| -> String {
            grid.ray(from, direction).map(|(_, cell)| *cell).collect()
        };
        assert_eq!(cells(Point2d::new(2, 1), Direction::Left), "ed");
        assert_eq!(cells(Point2d::new(2, 1), Direction::Up), "c");
        assert_eq!(cells(Point2d::new(2, 1), Direction::Right), "");
        assert_eq!(
            grid.ray(Point2d::new(2, 1), Direction8::UpLeft).next(),
            Some((Point2d::new(1, 0), &'b'))
        );
    }

    #[test]
    fn position_is_the_point_of_the_first_match() {
        let grid: Grid<char> = MAP.parse().unwrap();
        assert_eq!(grid.position(|cell| *cell > 'd'), Some(Point2d::new(1, 1)));
        assert_eq!(grid.position(|cell| *cell == 'z'), None);
    }

    #[test]
    fn positions_are_the_points_of_every_match_row_by_row() {
        let grid: Grid<char> = MAP.parse().unwrap();
        let vowels: Vec<_> = grid.positions(|cell| "ae".contains(*cell)).collect();
        assert_eq!(vowels, [Point2d::new(0, 0), Point2d::new(1, 1)]);
        assert_eq!(
            grid.positions(|cell| *cell > 'd').next(),
            grid.position(|cell| *cell > 'd')
        );
        assert_eq!(grid.positions(|_| true).count(), grid.len());
        assert_eq!(grid.positions(|cell| *cell == 'z').next(), None);
    }

    #[test]
    fn cells_are_converted_until_one_fails() {
        let digits: Grid<char> = "12\n34".parse().unwrap();
        let numbers = digits.clone().try_map(|cell| cell.to_digit(10).ok_or(cell));
        assert_eq!(numbers.map(|grid| grid[Point2d::new(1, 1)]), Ok(4));
        let letters: Grid<char> = "1x\ny4".parse().unwrap();
        assert_eq!(
            letters.try_map(|cell| cell.to_digit(10).ok_or(cell)).err(),
            Some('x')
        );
    }

    #[test]
    fn grid_is_flipped_and_transposed() {
        let grid: Grid<char> = MAP.parse().unwrap();
        assert_eq!(grid.flipped_horizontally().to_string(), "cba\nfed");
        assert_eq!(grid.flipped_vertically().to_string(), "def\nabc");
        let transposed = grid.transposed();
        assert_eq!(transposed.to_string(), "ad\nbe\ncf");
        assert_eq!((transposed.width(), transposed.height()), (2, 3));
        assert_eq!(transposed.transposed(), grid);
        let empty: Grid<char> = "".parse().unwrap();
        assert_eq!(empty.flipped_horizontally().transposed(), empty);
    }

    #[test]
    fn grid_is_built_from_its_size() {
        let grid = Grid::<i32>::from_fn(3, 2, |point| point.x + 10 * point.y).unwrap();
        assert_eq!(
            grid.cells().copied().collect::<Vec<_>>(),
            [0, 1, 2, 10, 11, 12]
        );
        assert_eq!(
            Grid::<char, usize>::filled(2, 3, '.').unwrap().to_string(),
            "..\n..\n.."
        );
        assert_eq!(
            Grid::<char>::filled(2, -3, '.'),
            Err(GridError::NegativeSize)
        );
    }
}

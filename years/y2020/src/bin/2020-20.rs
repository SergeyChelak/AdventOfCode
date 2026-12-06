use algo::{Direction, Grid, Point2d};
use launcher::{ExitCode, Result};

use std::collections::{HashMap, HashSet};
use std::str::FromStr;

fn main() -> ExitCode {
    launcher::run("Day 20: Jurassic Jigsaw", parse, part1, part2)
}

type Pixels = Grid<char, usize>;

struct TileRaw {
    id: usize,
    data: Pixels,
}

impl TileRaw {
    fn edges(&self) -> HashMap<TileEdge, Vec<Transformation>> {
        let mut collection = HashMap::new();

        let modify = |inp: &TileEdge,
                      op: Transformation,
                      store: &mut HashMap<TileEdge, Vec<Transformation>>|
         -> TileEdge {
            let val = match op {
                Transformation::Rotate => inp.rotated90(),
                Transformation::FlipVertical => inp.flipped_up_down(),
            };

            let mut arr = store.get(inp).cloned().unwrap_or(vec![]);
            arr.push(op);
            store.insert(val.clone(), arr);
            val
        };

        let mut edges = TileEdge::from(self);
        for _ in 0..4 {
            edges = modify(&edges, Transformation::Rotate, &mut collection); //current.rotated90();
            _ = modify(&edges, Transformation::FlipVertical, &mut collection); // next.flipped_up_down();
        }

        {
            for (k, v) in collection.iter() {
                let x = TileRaw {
                    id: 0,
                    data: transform_series(&self.data, v),
                };
                let e = TileEdge::from(&x);

                assert_eq!(e, *k);
            }
        }

        collection
    }

    fn col_chars(&self, col: usize) -> Vec<char> {
        self.data.rows().map(|arr| arr[col]).collect::<Vec<_>>()
    }

    fn row_chars(&self, row: usize) -> Vec<char> {
        self.data.row(row).map(<[char]>::to_vec).unwrap_or_default()
    }

    fn rows(&self) -> usize {
        self.data.height()
    }

    fn cols(&self) -> usize {
        self.data.width()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct TileEdge {
    top: u16,
    right: u16,
    bottom: u16,
    left: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Transformation {
    Rotate,
    FlipVertical,
}

impl TileEdge {
    fn rotated90(&self) -> Self {
        Self {
            top: reverse_bits(self.left),
            right: self.top,
            bottom: reverse_bits(self.right),
            left: self.bottom,
        }
    }

    fn flipped_up_down(&self) -> Self {
        Self {
            top: self.bottom,
            right: reverse_bits(self.right),
            bottom: self.top,
            left: reverse_bits(self.left),
        }
    }

    // fn flipped_left_right(&self) -> Self {
    //     Self {
    //         top: reverse_bits(self.top),
    //         right: self.left,
    //         bottom: reverse_bits(self.bottom),
    //         left: self.right,
    //     }
    // }
}

impl From<&TileRaw> for TileEdge {
    fn from(value: &TileRaw) -> Self {
        let top = number_from_chars(&value.row_chars(0));
        let bottom = number_from_chars(&value.row_chars(value.rows() - 1));

        let left = number_from_chars(&value.col_chars(0));
        let right = number_from_chars(&value.col_chars(value.cols() - 1));

        Self {
            top,
            right,
            bottom,
            left,
        }
    }
}

const TILE_SIZE: usize = 10;

fn number_from_chars(chars: &[char]) -> u16 {
    assert!(chars.len() == TILE_SIZE);
    chars
        .iter()
        .map(|ch| if *ch == '#' { 1 } else { 0 })
        .rev()
        .fold(0u16, |acc, val| acc << 1 | val)
}

fn reverse_bits(mut number: u16) -> u16 {
    let mut result = 0;
    for _ in 0..TILE_SIZE {
        result = result << 1 | number & 1;
        number >>= 1;
    }
    result
}

impl FromStr for TileRaw {
    type Err = launcher::Error;

    fn from_str(value: &str) -> Result<Self> {
        let lines = value.split('\n').map(|s| s.trim()).collect::<Vec<_>>();

        if lines.len() <= 1 {
            return Err(format!("a tile without pixels: `{value}`").into());
        }

        let id = {
            let prefix = "Tile ";
            let s = lines[0];
            s.strip_prefix(prefix)
                .and_then(|id| id.strip_suffix(':'))
                .and_then(|id| id.parse::<usize>().ok())
                .ok_or_else(|| format!("unknown tile header `{s}`"))?
        };

        let data = lines[1..]
            .iter()
            .map(|s| s.trim().chars().collect::<Vec<_>>())
            .collect::<Vec<_>>();

        let is_row_of_pixels = |chars: &Vec<char>| {
            chars.len() == TILE_SIZE && chars.iter().all(|ch| matches!(ch, '#' | '.'))
        };
        if data.len() != TILE_SIZE || !data.iter().all(is_row_of_pixels) {
            return Err(format!(
                "tile {id} is not {TILE_SIZE} rows of {TILE_SIZE} pixels `#` or `.`"
            )
            .into());
        }

        let data = Grid::from_rows(data)?;
        Ok(Self { id, data })
    }
}

#[derive(Debug, Default)]
struct Constraints {
    top: Option<u16>,
    right: Option<u16>,
    bottom: Option<u16>,
    left: Option<u16>,
}

impl Constraints {
    fn is_satisfy(&self, edge: &TileEdge) -> bool {
        let mut result = true;

        if let Some(top) = self.top {
            result &= top == edge.top;
        }

        if let Some(right) = self.right {
            result &= right == edge.right;
        }

        if let Some(bottom) = self.bottom {
            result &= bottom == edge.bottom;
        }

        if let Some(left) = self.left {
            result &= left == edge.left;
        }

        result
    }
}

#[derive(Debug, Clone)]
struct Disposition {
    tile_id: usize,
    edges: TileEdge,
}

struct TileLayout {
    store: Grid<Option<Disposition>, usize>,
    dim: usize,
}

impl TileLayout {
    fn new(dim: usize) -> Result<Self> {
        Ok(Self {
            store: Grid::filled(dim, dim, None)?,
            dim,
        })
    }

    /// The places are numbered row by row.
    fn point(&self, pos: usize) -> Point2d<usize> {
        Point2d::new(pos % self.dim, pos / self.dim)
    }

    fn at_end(&self, pos: usize) -> bool {
        pos >= self.dim * self.dim
    }

    fn set(&mut self, pos: usize, value: Disposition) {
        let point = self.point(pos);
        self.store[point] = Some(value);
    }

    fn get(&self, pos: usize) -> Option<&Disposition> {
        if self.at_end(pos) {
            return None;
        }
        self.store[self.point(pos)].as_ref()
    }

    fn remove(&mut self, pos: usize) {
        let point = self.point(pos);
        self.store[point] = None;
    }

    fn constraints(&self, pos: usize) -> Constraints {
        let edges = |direction: Direction| {
            let (_, neighbor) = self.store.neighbor(self.point(pos), direction)?;
            Some(&neighbor.as_ref()?.edges)
        };

        Constraints {
            top: edges(Direction::Up).map(|edges| edges.bottom),
            right: edges(Direction::Right).map(|edges| edges.left),
            bottom: edges(Direction::Down).map(|edges| edges.top),
            left: edges(Direction::Left).map(|edges| edges.right),
        }
    }

    fn product(&self) -> Option<usize> {
        let last = self.dim.checked_sub(1)?;
        let tile_id = |x: usize, y: usize| {
            let tile = self.store.get(Point2d::new(x, y))?.as_ref()?;
            Some(tile.tile_id)
        };
        Some(tile_id(0, 0)? * tile_id(last, 0)? * tile_id(0, last)? * tile_id(last, last)?)
    }
}

#[derive(Default)]
struct TileDataStore {
    edges: HashMap<usize, Vec<TileEdge>>,
    transformations: HashMap<(usize, TileEdge), Vec<Transformation>>,
    data: HashMap<usize, Pixels>,
}

impl TileDataStore {
    fn new() -> Self {
        Default::default()
    }

    fn with(raw_tiles: &[TileRaw]) -> Self {
        let mut store = Self::new();
        store.fill_store(raw_tiles);
        store
    }

    fn fill_store(&mut self, raw_tiles: &[TileRaw]) {
        raw_tiles.iter().for_each(|raw| {
            let id = raw.id;
            self.data.insert(id, raw.data.clone());

            let edges = raw.edges();
            self.edges.insert(id, edges.keys().cloned().collect());

            for (k, v) in edges.into_iter() {
                self.transformations.insert((id, k), v);
            }
        });
    }

    fn find(
        &self,
        constraints: &Constraints,
        exclude_set: &HashSet<usize>,
    ) -> Vec<(usize, TileEdge)> {
        let mut result = Vec::new();
        for (k, v) in self.edges.iter() {
            if exclude_set.contains(k) {
                continue;
            }
            for edge in v {
                if !constraints.is_satisfy(edge) {
                    continue;
                }
                result.push((*k, edge.clone()));
            }
        }
        result
    }

    fn transformations(&self, disp: &Disposition) -> &[Transformation] {
        self.transformations
            .get(&(disp.tile_id, disp.edges.clone()))
            .expect("transformations can't be None")
    }

    fn data(&self, id: usize) -> &Pixels {
        self.data.get(&id).expect("data can't be missed")
    }
}

fn dfs(
    tile_store: &TileDataStore,
    matrix: &mut TileLayout,
    pos: usize,
    in_use: &mut HashSet<usize>,
) -> bool {
    if matrix.at_end(pos) {
        return true;
    }

    let constraints = matrix.constraints(pos);
    let options = tile_store.find(&constraints, in_use);

    for (id, edges) in options {
        in_use.insert(id);
        let disp = Disposition { tile_id: id, edges };
        matrix.set(pos, disp);
        if dfs(tile_store, matrix, pos + 1, in_use) {
            return true;
        }
        matrix.remove(pos);
        in_use.remove(&id);
    }

    false
}

fn parse(input: &str) -> Result<Vec<TileRaw>> {
    input.trim().split("\n\n").map(str::parse).collect()
}

fn make_layout(tiles: &[TileRaw]) -> Result<(TileLayout, TileDataStore)> {
    let dim = tiles.len().isqrt();
    if dim * dim != tiles.len() {
        return Err(format!("{} tiles do not make a square", tiles.len()).into());
    }

    let tile_store = TileDataStore::with(tiles);
    let mut layout = TileLayout::new(dim)?;
    let is_ok = dfs(&tile_store, &mut layout, 0, &mut HashSet::new());

    if !is_ok {
        return Err("the tiles cannot be arranged into a square".into());
    }

    Ok((layout, tile_store))
}

fn part1(tiles: &[TileRaw]) -> Result<usize> {
    make_layout(tiles)?
        .0
        .product()
        .ok_or("a corner of the layout is empty".into())
}

fn part2(tiles: &[TileRaw]) -> Result<usize> {
    let (layout, tile_store) = make_layout(tiles)?;
    let dim = tiles.len().isqrt();
    let (mut image, pixels) = assemble_image(layout, tile_store, dim)?;

    let mut result = pixels;
    let pattern = build_pattern();
    let cols = 1 + pattern.iter().map(|p| p.x).max().unwrap_or(0);
    let rows = 1 + pattern.iter().map(|p| p.y).max().unwrap_or(0);
    for _ in 0..4 {
        for _ in 0..2 {
            image = transform(&image, Transformation::FlipVertical);
            let val = check_pattern(&image, &pattern, rows, cols);
            result = result.min(pixels - val);
        }
        image = transform(&image, Transformation::Rotate);
    }
    Ok(result)
}

fn assemble_image(
    layout: TileLayout,
    tile_store: TileDataStore,
    dim: usize,
) -> Result<(Pixels, usize)> {
    let reduced_dim = TILE_SIZE - 2;
    let image_dim = dim * reduced_dim;
    let mut image = Pixels::filled(image_dim, image_dim, 'x')?;

    let mut pixels = 0;
    for r in 0..dim {
        for c in 0..dim {
            let pos = r * dim + c;
            let disp = layout.get(pos).expect("Can't be none");
            let trans = tile_store.transformations(disp);
            let data = transform_series(tile_store.data(disp.tile_id), trans);

            for (p, val) in without_border(&data)?.iter() {
                let place = Point2d::new(reduced_dim * c + p.x, reduced_dim * r + p.y);
                assert_eq!(image[place], 'x');
                image[place] = *val;
                if *val == '#' {
                    pixels += 1;
                }
            }
        }
    }
    // debug validation
    {
        let valid_fill = image.cells().all(|ch| *ch != 'x');
        assert!(valid_fill);
    }

    Ok((image, pixels))
}

/// The pixels of a tile without its border: the outermost rows and columns.
fn without_border(tile: &Pixels) -> Result<Pixels> {
    let size = TILE_SIZE - 2;
    let inner = Pixels::from_fn(size, size, |p| tile[Point2d::new(p.x + 1, p.y + 1)])?;
    Ok(inner)
}

fn transform_series(data: &Pixels, series: &[Transformation]) -> Pixels {
    series
        .iter()
        .fold(data.clone(), |acc, t| transform(&acc, *t))
}

fn transform(data: &Pixels, t: Transformation) -> Pixels {
    match t {
        Transformation::Rotate => data.transposed().flipped_horizontally(),
        Transformation::FlipVertical => data.flipped_vertically(),
    }
}

/// Counts image pixels covered by the pattern; `rows` and `cols` are the pattern size.
fn check_pattern(image: &Pixels, pattern: &[Point2d<usize>], rows: usize, cols: usize) -> usize {
    let mut sum = 0;

    for r in 0..(image.height() + 1).saturating_sub(rows) {
        for c in 0..(image.width() + 1).saturating_sub(cols) {
            let corner = Point2d::new(c, r);
            let is_match = pattern.iter().all(|p| image[*p + corner] == '#');
            if is_match {
                sum += pattern.len();
            }
        }
    }
    sum
}

fn build_pattern() -> Vec<Point2d<usize>> {
    " x                  #
      x#    ##    ##    ###
      x #  #  #  #  #  #
    "
    .split('\n')
    .map(|s| s.trim())
    .filter(|s| !s.is_empty())
    .enumerate()
    .flat_map(|(r, row)| {
        row.chars()
            .skip(1)
            .enumerate()
            .filter(|(_, ch)| *ch == '#')
            .map(|(c, _)| Point2d::new(c, r))
            .collect::<Vec<_>>()
    })
    .collect::<Vec<_>>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bit_manipulation() {
        let inp = "..##.#..#.";
        let inp_val = number_from_chars(&inp.chars().collect::<Vec<_>>());
        let rev_val = number_from_chars(&inp.chars().rev().collect::<Vec<_>>());

        assert_eq!(reverse_bits(inp_val), rev_val);
        assert_eq!(reverse_bits(rev_val), inp_val);
    }

    #[test]
    fn tile_rotate90() -> Result<()> {
        let raw = raw_tile()?;
        let original = TileEdge::from(&raw);
        let rot90 = original.rotated90();
        let rot180 = rot90.rotated90();
        let rot270 = rot180.rotated90();
        let rot360 = rot270.rotated90();
        assert_eq!(original, rot360);
        Ok(())
    }

    #[test]
    fn tile_flip() -> Result<()> {
        let raw = raw_tile()?;
        let original = TileEdge::from(&raw);
        let flipped_ud = original.flipped_up_down();
        assert_eq!(original, flipped_ud.flipped_up_down());

        // let flipped_lr = original.flipped_left_right();
        // assert_eq!(original, flipped_lr.flipped_left_right());
        Ok(())
    }

    #[test]
    fn case1() -> Result<()> {
        assert_eq!(part1(&example()?)?, 20899048083289);
        Ok(())
    }

    #[test]
    fn case2() -> Result<()> {
        assert_eq!(part2(&example()?)?, 273);
        Ok(())
    }

    #[test]
    fn transform_match() -> Result<()> {
        let original = raw_tile()?;

        let rot = TileRaw {
            id: 0,
            data: transform(&original.data, Transformation::Rotate),
        };

        let orig_edges = TileEdge::from(&original);
        let rot_edges = TileEdge::from(&rot);

        assert_eq!(rot_edges, orig_edges.rotated90());
        Ok(())
    }

    #[test]
    fn build_pattern_test() {
        let pattern = build_pattern();
        assert_eq!(15, pattern.len());
        assert!(pattern.contains(&Point2d::new(18usize, 0)));
        assert!(pattern.contains(&Point2d::new(0usize, 1)));
        assert!(pattern.contains(&Point2d::new(18usize, 1)));
        assert!(pattern.contains(&Point2d::new(19usize, 1)));
        assert!(pattern.contains(&Point2d::new(1usize, 2)));
        assert!(pattern.contains(&Point2d::new(16usize, 2)));
    }

    #[test]
    fn pattern_matching() -> Result<()> {
        let rows = ".#.#..#.##...#.##..#####
        ###....#.#....#..#......
        ##.##.###.#.#..######...
        ###.#####...#.#####.#..#
        ##.#....#.##.####...#.##
        ...########.#....#####.#
        ....#..#...##..#.#.###..
        .####...#..#.....#......
        #..#.##..#..###.#.##....
        #.####..#.####.#.#.###..
        ###.#.#...#.######.#..##
        #.####....##..########.#
        ##..##.#...#...#.#.#.#..
        ...#..#..#.#.##..###.###
        .#.#....#.##.#...###.##.
        ###.#...#..#.##.######..
        .#.#.###.##.##.#..#.##..
        .####.###.#...###.#..#.#
        ..#.#..#..#.#.#.####.###
        #..####...#.#.#.###.###.
        #####..#####...###....##
        #.##..#..#...#..####...#
        .#.###..##..##..####.##.
        ...###...##...#...#..###"
            .trim()
            .split('\n')
            .filter(|s| !s.is_empty())
            .map(|s| s.trim().chars());
        let mut inp = Pixels::from_rows(rows)?;

        inp = inp
            .transposed()
            .flipped_horizontally()
            .flipped_horizontally();

        println!("{inp}");

        let pattern = build_pattern();
        let cols = 1 + pattern.iter().map(|p| p.x).max().unwrap_or(0);
        let rows = 1 + pattern.iter().map(|p| p.y).max().unwrap_or(0);

        let count = check_pattern(&inp, &pattern, rows, cols);
        assert_eq!(30, count);
        Ok(())
    }

    #[test]
    fn pattern_at_image_edge() -> Result<()> {
        let image: Pixels = [
            "#...................#.",
            "..#....##....##....###",
            "...#..#..#..#..#..#...",
        ]
        .join("\n")
        .parse()?;
        let pattern = build_pattern();
        assert_eq!(pattern.len(), check_pattern(&image, &pattern, 3, 20));
        Ok(())
    }

    fn raw_tile() -> Result<TileRaw> {
        "Tile 2311:
        ..##.#..#.
        ##..#.....
        #...##..#.
        ####.#...#
        ##.##.###.
        ##...#.###
        .#.#.#..##
        ..#....#..
        ###...#.#.
        ..###..###"
            .parse()
    }

    fn example() -> Result<Vec<TileRaw>> {
        let inp = "Tile 2311:
        ..##.#..#.
        ##..#.....
        #...##..#.
        ####.#...#
        ##.##.###.
        ##...#.###
        .#.#.#..##
        ..#....#..
        ###...#.#.
        ..###..###

        Tile 1951:
        #.##...##.
        #.####...#
        .....#..##
        #...######
        .##.#....#
        .###.#####
        ###.##.##.
        .###....#.
        ..#.#..#.#
        #...##.#..

        Tile 1171:
        ####...##.
        #..##.#..#
        ##.#..#.#.
        .###.####.
        ..###.####
        .##....##.
        .#...####.
        #.##.####.
        ####..#...
        .....##...

        Tile 1427:
        ###.##.#..
        .#..#.##..
        .#.##.#..#
        #.#.#.##.#
        ....#...##
        ...##..##.
        ...#.#####
        .#.####.#.
        ..#..###.#
        ..##.#..#.

        Tile 1489:
        ##.#.#....
        ..##...#..
        .##..##...
        ..#...#...
        #####...#.
        #..#.#.#.#
        ...#.#.#..
        ##.#...##.
        ..##.##.##
        ###.##.#..

        Tile 2473:
        #....####.
        #..#.##...
        #.##..#...
        ######.#.#
        .#...#.#.#
        .#########
        .###.#..#.
        ########.#
        ##...##.#.
        ..###.#.#.

        Tile 2971:
        ..#.#....#
        #...###...
        #.#.###...
        ##.##..#..
        .#####..##
        .#..####.#
        #..#.#..#.
        ..####.###
        ..#.#.###.
        ...#.#.#.#

        Tile 2729:
        ...#.#.#.#
        ####.#....
        ..#.#.....
        ....#..#.#
        .##..##.#.
        .#.####...
        ####.#.#..
        ##.####...
        ##..#.##..
        #.##...##.

        Tile 3079:
        #.#.#####.
        .#..######
        ..#.......
        ######....
        ####.#..#.
        .#...#.##.
        #.#####.##
        ..#.###...
        ..#.......
        ..#.###...
";
        parse(inp)
    }
}

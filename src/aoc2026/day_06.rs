use crate::{
    solution::Solution,
    utils::{get_first_position, not_found, Point2d, Transformable2d, UnweightedGraph, Vec2},
};

use std::{collections::HashSet, io};

type Int = isize;
type Point = Point2d<Int>;

pub struct AoC2026_06 {
    graph: UnweightedGraph<Int>,
}

impl AoC2026_06 {
    pub fn new() -> io::Result<Self> {
        let data = std::fs::read_to_string("input/aoc2026_06")?;
        Ok(Self::parse_data(&data))
    }

    fn parse_data(data: &str) -> Self {
        Self::parse_lines(&data.lines().collect::<Vec<_>>())
    }

    fn parse_lines<T: AsRef<str>>(lines: &[T]) -> Self {
        let mut graph = UnweightedGraph::new();
        for line in lines
            .iter()
            .map(|elem| elem.as_ref().trim())
            .filter(|s| !s.is_empty())
        {
            let (p, links) = line
                .split_once('-')
                .expect("Failed to split <V>-<Links> format");
            let p = p.parse::<Int>().expect("<V> must be integer");
            for elem in links.split(',') {
                let q = elem.parse::<Int>().expect("<Link> must be integer");
                graph.add_undirected_edge(p, q);
            }
        }
        Self { graph }
    }

    fn locate(&self, anchors: &[(Int, Point)], id: Int) -> Option<Point> {
        let grid = layout(&self.graph)?;
        let (origin, origin_target) = anchors.first()?;
        orientations(&grid).find_map(|grid| {
            let offset = origin_target.sub(&position(&grid, *origin)?);
            let place = |id: Int| Some(position(&grid, id)?.add(&offset));
            anchors
                .iter()
                .all(|(anchor, target)| place(*anchor) == Some(*target))
                .then(|| place(id))
                .flatten()
        })
    }
}

impl Solution for AoC2026_06 {
    fn part_one(&self) -> String {
        layout(&self.graph)
            .and_then(|rows| rows.get(rows.len() / 2)?.get(rows.len() / 2).copied())
            .map(|id| id.to_string())
            .unwrap_or_else(not_found)
    }

    fn part_two(&self) -> String {
        let anchors = [
            (1, Point::new(47, 30)),
            (2, Point::new(29, 59)),
            (3, Point::new(56, 35)),
        ];
        let target = 2026;
        self.locate(&anchors, target)
            .map(|p| format!("{},{}", p.x, p.y))
            .unwrap_or_else(not_found)
    }

    fn description(&self) -> String {
        "Day 6: Obscured Airfield".to_string()
    }
}

fn layout(g: &UnweightedGraph<Int>) -> Option<Vec2<Int>> {
    let corner = g.iter().find(|(_, adj)| adj.len() == 2).map(|(p, _)| *p)?;
    let mut placed = HashSet::from([corner]);
    let mut row = vec![corner];
    let mut current = *g.neighbors(&corner)?.iter().next()?;
    loop {
        row.push(current);
        placed.insert(current);
        let adjacent = g.neighbors(&current)?;
        if adjacent.len() == 2 {
            break;
        }
        current = *adjacent
            .iter()
            .find(|q| !placed.contains(*q) && g.neighbors(q).is_some_and(|adj| adj.len() < 4))?;
    }

    let mut rows = vec![row];
    while placed.len() < g.vertex_count() {
        let next = rows
            .last()?
            .iter()
            .map(|p| {
                g.neighbors(p)?
                    .iter()
                    .find(|q| !placed.contains(*q))
                    .copied()
            })
            .collect::<Option<Vec<_>>>()?;
        placed.extend(next.iter().copied());
        rows.push(next);
    }
    Some(rows)
}

fn orientations(grid: &Vec2<Int>) -> impl Iterator<Item = Vec2<Int>> {
    [grid.clone(), grid.transposed()]
        .into_iter()
        .flat_map(|grid| [grid.flipped_horizontally(), grid])
        .flat_map(|grid| [grid.flipped_vertically(), grid])
}

fn position(grid: &Vec2<Int>, id: Int) -> Option<Point> {
    get_first_position(grid, id).map(|p| Point::new(p.x as Int, p.y as Int))
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn aoc2026_06_input_load_test() -> io::Result<()> {
        let sol = make_solution()?;
        assert!(!sol.graph.is_empty());
        Ok(())
    }

    #[test]
    fn aoc2026_06_correctness_part_1() -> io::Result<()> {
        let sol = make_solution()?;
        assert_eq!(sol.part_one(), "922");
        Ok(())
    }

    #[test]
    fn aoc2026_06_correctness_part_2() -> io::Result<()> {
        let sol = make_solution()?;
        assert_eq!(sol.part_two(), "33,42");
        Ok(())
    }

    #[test]
    fn aoc2026_06_example1() {
        let sol = make_test_solution();
        assert_eq!(sol.part_one(), "6");
    }

    #[test]
    fn aoc2026_06_example2() {
        let sol = make_test_solution();
        let anchors = [
            (1, Point::new(11, 20)),
            (2, Point::new(10, 22)),
            (3, Point::new(12, 20)),
        ];
        assert_eq!(sol.locate(&anchors, 7), Some(Point::new(12, 22)));
    }

    fn make_test_solution() -> AoC2026_06 {
        let lines = ["7-8", "6-9,8", "1-4,6", "5-7,6,2", "9-2,4", "3-1", "8-3"];
        AoC2026_06::parse_lines(&lines)
    }

    fn make_solution() -> io::Result<AoC2026_06> {
        AoC2026_06::new()
    }
}

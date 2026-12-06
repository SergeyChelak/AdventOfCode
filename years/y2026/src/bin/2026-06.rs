use algo::{Grid, Point2d, UnweightedGraph};
use launcher::{ExitCode, Result};

use std::collections::HashSet;

fn main() -> ExitCode {
    launcher::run("Day 6: Obscured Airfield", parse, part1, part2)
}

type Int = isize;
type Point = Point2d<Int>;
type Graph = UnweightedGraph<Int>;
type Layout = Grid<Int, Int>;

fn parse(input: &str) -> Result<Graph> {
    let mut graph = Graph::new();
    for (p, links) in parsing::lines_with(input, parse_line)? {
        for q in links {
            graph.add_undirected_edge(p, q);
        }
    }
    Ok(graph)
}

fn parse_line(line: &str) -> parsing::Result<(Int, Vec<Int>)> {
    let (p, links) = parsing::pair(line, '-')?;
    Ok((parsing::value(p)?, parsing::list(links, ',')?))
}

fn part1(graph: &Graph) -> Result<Int> {
    let grid = layout(graph).ok_or("the links do not form a grid")?;
    let middle = grid.height() / 2;
    let id = grid.get(Point::new(middle, middle));
    id.copied().ok_or("the grid has no middle".into())
}

fn part2(graph: &Graph) -> Result<String> {
    let anchors = [
        (1, Point::new(47, 30)),
        (2, Point::new(29, 59)),
        (3, Point::new(56, 35)),
    ];
    let target = 2026;
    let p = locate(graph, &anchors, target).ok_or("no orientation of the grid fits the anchors")?;
    Ok(format!("{},{}", p.x, p.y))
}

fn locate(graph: &Graph, anchors: &[(Int, Point)], id: Int) -> Option<Point> {
    let grid = layout(graph)?;
    let (origin, origin_target) = anchors.first()?;
    orientations(&grid).find_map(|grid| {
        let offset = *origin_target - position(&grid, *origin)?;
        let place = |id: Int| Some(position(&grid, id)? + offset);
        anchors
            .iter()
            .all(|(anchor, target)| place(*anchor) == Some(*target))
            .then(|| place(id))
            .flatten()
    })
}

fn layout(g: &Graph) -> Option<Layout> {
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
    Layout::from_rows(rows).ok()
}

fn orientations(grid: &Layout) -> impl Iterator<Item = Layout> {
    [grid.clone(), grid.transposed()]
        .into_iter()
        .flat_map(|grid| [grid.flipped_horizontally(), grid])
        .flat_map(|grid| [grid.flipped_vertically(), grid])
}

fn position(grid: &Layout, id: Int) -> Option<Point> {
    grid.position(|&cell| cell == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";

    #[test]
    fn example1() -> Result<()> {
        let graph = parse(EXAMPLE)?;
        assert_eq!(part1(&graph)?, 6);
        Ok(())
    }

    #[test]
    fn example2() -> Result<()> {
        let graph = parse(EXAMPLE)?;
        let anchors = [
            (1, Point::new(11, 20)),
            (2, Point::new(10, 22)),
            (3, Point::new(12, 20)),
        ];
        assert_eq!(locate(&graph, &anchors, 7), Some(Point::new(12, 22)));
        Ok(())
    }
}

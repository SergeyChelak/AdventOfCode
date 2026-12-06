use crate::{
    solution::Solution,
    utils::{bounds, not_found, Point2d},
};

use std::{
    collections::{hash_map::Keys, HashMap, HashSet},
    hash::Hash,
    io,
};

pub struct AoC2026_06 {
    graph: Graph<Int>,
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
        let mut graph = Graph::new();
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
                graph.bidirectional_link(p, q);
            }
        }
        Self { graph }
    }
}

impl Solution for AoC2026_06 {
    fn part_one(&self) -> String {
        let Some(bimap) = fill_map(&self.graph) else {
            return not_found();
        };

        let Some(bounds) = bounds(bimap.second_keys().collect::<Vec<_>>()) else {
            return not_found();
        };

        let center = Point::new(
            (bounds.low.x + bounds.high.x) / 2,
            (bounds.low.y + bounds.high.y) / 2,
        );

        bimap
            .get_by_second(&center)
            .map(|id| id.to_string())
            .unwrap_or(not_found())
    }

    // fn part_two(&self) -> String {
    // }

    fn description(&self) -> String {
        "Day 6: Obscured Airfield".to_string()
    }
}

type Bimap = BidirectionalMap<Int, Point>;

fn fill_map(g: &Graph<Int>) -> Option<Bimap> {
    let mut bimap = Bimap::new();

    let p = g
        .iter()
        .find(|(_, adj)| adj.len() == 2)
        .map(|(p, _)| *p)
        .expect("At least 1 vertex must be present");

    bimap.insert(p, Point::zero());
    if process(g, &mut bimap) {
        return Some(bimap);
    };
    None
}

fn process(g: &Graph<Int>, map: &mut Bimap) -> bool {
    if g.len() == map.len() {
        return true;
    }

    let Some((p, unresolved)) = map
        .first_keys()
        .filter_map(|p| {
            let adjacent = g
                .linked(p)?
                .iter()
                .filter(|id| !map.contains_first(*id))
                .copied()
                .collect::<Vec<_>>();

            if adjacent.is_empty() {
                return None;
            }

            Some((*p, adjacent))
        })
        .min_by_key(|(_, unresolved)| unresolved.len())
    else {
        return false;
    };

    let Some(vertex) = map.get_by_first(&p).cloned() else {
        return false;
    };

    let id = unresolved[0];
    for candidate in [vertex.up(), vertex.down(), vertex.left(), vertex.right()] {
        if map.contains_second(&candidate) || !fits(g, map, id, &candidate) {
            continue;
        }
        map.insert(id, candidate);
        if process(g, map) {
            return true;
        }
        map.remove_by_first(&id);
    }

    false
}

fn fits(g: &Graph<Int>, map: &Bimap, id: Int, candidate: &Point) -> bool {
    let Some(adjacent) = g.linked(&id) else {
        return false;
    };
    adjacent.iter().all(|q| match map.get_by_first(q) {
        Some(placed) => (placed.x - candidate.x).abs() + (placed.y - candidate.y).abs() == 1,
        None => true,
    })
}

struct BidirectionalMap<A: Hash + Eq + Clone, B: Hash + Eq + Clone> {
    a_b: HashMap<A, B>,
    b_a: HashMap<B, A>,
}

impl<A: Hash + Eq + Clone, B: Hash + Eq + Clone> BidirectionalMap<A, B> {
    fn new() -> Self {
        Self {
            a_b: HashMap::new(),
            b_a: HashMap::new(),
        }
    }

    /// it's caller responsibility to keep keys & values unique
    fn insert(&mut self, a: A, b: B) {
        self.a_b.insert(a.clone(), b.clone());
        self.b_a.insert(b, a);
        assert_eq!(self.a_b.len(), self.b_a.len());
    }

    fn remove_by_first(&mut self, a: &A) {
        let Some(second) = self.a_b.remove(a) else {
            return;
        };
        let first = self.b_a.remove(&second).expect("2nd value is missing");
        assert!(first == *a);
    }

    fn get_by_first(&self, a: &A) -> Option<&B> {
        self.a_b.get(a)
    }

    fn get_by_second(&self, b: &B) -> Option<&A> {
        self.b_a.get(b)
    }

    fn len(&self) -> usize {
        self.a_b.len()
    }

    fn first_keys(&self) -> Keys<'_, A, B> {
        self.a_b.keys()
    }

    fn second_keys(&self) -> Keys<'_, B, A> {
        self.b_a.keys()
    }

    fn contains_first(&self, a: &A) -> bool {
        self.a_b.contains_key(a)
    }

    fn contains_second(&self, b: &B) -> bool {
        self.b_a.contains_key(b)
    }
}

struct Graph<T: Hash + Eq + Copy> {
    store: HashMap<T, HashSet<T>>,
}

impl<T: Hash + Eq + Copy> Graph<T> {
    fn new() -> Self {
        Self {
            store: HashMap::new(),
        }
    }

    fn iter(&self) -> std::collections::hash_map::Iter<'_, T, HashSet<T>> {
        self.store.iter()
    }

    fn directional_link(&mut self, p: T, q: T) -> bool {
        let entry = self.store.entry(p).or_default();
        entry.insert(q)
    }

    fn bidirectional_link(&mut self, p: T, q: T) -> bool {
        let pq = self.directional_link(p, q);
        let qp = self.directional_link(q, p);
        pq || qp
    }

    #[allow(unused)]
    fn is_empty(&self) -> bool {
        self.store.is_empty()
    }

    fn linked(&self, p: &T) -> Option<&HashSet<T>> {
        self.store.get(p)
    }

    fn len(&self) -> usize {
        self.store.len()
    }
}

type Int = isize;
type Point = Point2d<Int>;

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
        assert_eq!(sol.part_two(), "");
        Ok(())
    }

    #[test]
    fn aoc2026_06_example1() {
        let sol = make_test_solution();
        assert_eq!(sol.part_one(), "6");
    }

    fn make_test_solution() -> AoC2026_06 {
        let lines = ["7-8", "6-9,8", "1-4,6", "5-7,6,2", "9-2,4", "3-1", "8-3"];
        AoC2026_06::parse_lines(&lines)
    }

    fn make_solution() -> io::Result<AoC2026_06> {
        AoC2026_06::new()
    }
}

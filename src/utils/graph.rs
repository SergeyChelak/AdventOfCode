use std::{
    collections::{HashMap, HashSet},
    hash::Hash,
};

pub struct UnweightedGraph<T: Hash + Eq + Copy> {
    store: HashMap<T, HashSet<T>>,
}

impl<T: Hash + Eq + Copy> UnweightedGraph<T> {
    pub fn new() -> Self {
        Self {
            store: HashMap::new(),
        }
    }

    pub fn iter(&self) -> std::collections::hash_map::Iter<'_, T, HashSet<T>> {
        self.store.iter()
    }

    pub fn add_directed_edge(&mut self, from: T, to: T) -> bool {
        self.store.entry(to).or_default();
        self.store.entry(from).or_default().insert(to)
    }

    pub fn add_undirected_edge(&mut self, a: T, b: T) -> bool {
        let forward = self.add_directed_edge(a, b);
        let backward = self.add_directed_edge(b, a);
        forward || backward
    }

    #[allow(unused)]
    pub fn is_empty(&self) -> bool {
        self.store.is_empty()
    }

    pub fn neighbors(&self, vertex: &T) -> Option<&HashSet<T>> {
        self.store.get(vertex)
    }

    pub fn vertex_count(&self) -> usize {
        self.store.len()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn unweighted_graph_add_directed_edge() {
        let mut graph = UnweightedGraph::new();
        assert!(graph.add_directed_edge(1, 2));
        assert!(!graph.add_directed_edge(1, 2));
        assert_eq!(graph.neighbors(&1), Some(&HashSet::from([2])));
        assert!(!graph.neighbors(&2).is_some_and(|adj| adj.contains(&1)));
    }

    #[test]
    fn unweighted_graph_vertex_count_includes_edge_targets() {
        let mut graph = UnweightedGraph::new();
        graph.add_directed_edge(1, 2);
        assert_eq!(graph.vertex_count(), 2);
        assert_eq!(graph.neighbors(&2), Some(&HashSet::new()));
    }

    #[test]
    fn unweighted_graph_add_undirected_edge() {
        let mut graph = UnweightedGraph::new();
        assert!(graph.add_undirected_edge(1, 2));
        assert_eq!(graph.neighbors(&1), Some(&HashSet::from([2])));
        assert_eq!(graph.neighbors(&2), Some(&HashSet::from([1])));
        assert_eq!(graph.vertex_count(), 2);
    }
}

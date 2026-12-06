use std::{
    collections::{HashMap, HashSet},
    hash::Hash,
};

/// A graph whose edges have no weights. Its vertices are values of any type that can be hashed.
#[derive(Debug, Clone)]
pub struct UnweightedGraph<T> {
    store: HashMap<T, HashSet<T>>,
}

impl<T> Default for UnweightedGraph<T> {
    fn default() -> Self {
        Self {
            store: HashMap::new(),
        }
    }
}

impl<T: Hash + Eq> UnweightedGraph<T> {
    pub fn new() -> Self {
        Self::default()
    }

    /// The vertices, each with the vertices its edges lead to, in no particular order.
    pub fn iter(&self) -> impl Iterator<Item = (&T, &HashSet<T>)> {
        self.store.iter()
    }

    /// Adds an edge that leads one way, and its vertices if they are new.
    /// Returns `false` if the graph already had this edge.
    pub fn add_directed_edge(&mut self, from: T, to: T) -> bool
    where
        T: Clone,
    {
        self.store.entry(to.clone()).or_default();
        self.store.entry(from).or_default().insert(to)
    }

    /// Adds an edge that leads both ways, and its vertices if they are new.
    /// Returns `false` if the graph already had this edge in both directions.
    pub fn add_undirected_edge(&mut self, a: T, b: T) -> bool
    where
        T: Clone,
    {
        let forward = self.add_directed_edge(a.clone(), b.clone());
        let backward = self.add_directed_edge(b, a);
        forward || backward
    }

    pub fn is_empty(&self) -> bool {
        self.store.is_empty()
    }

    /// The vertices the edges of a vertex lead to, or `None` if the graph has no such vertex.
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

use std::{borrow::Borrow, hash::Hash};

use indexmap::IndexMap;
pub use indexmap::IndexSet;

/// A graph whose edges have no weights. Its vertices are values of any type that can be hashed.
///
/// The graph remembers the order in which its vertices and edges were added: the vertices,
/// and the neighbors of a vertex, are always listed in that order.
#[derive(Debug, Clone)]
pub struct UnweightedGraph<T> {
    store: IndexMap<T, IndexSet<T>>,
}

impl<T> Default for UnweightedGraph<T> {
    fn default() -> Self {
        Self {
            store: IndexMap::new(),
        }
    }
}

impl<T: Hash + Eq> UnweightedGraph<T> {
    pub fn new() -> Self {
        Self::default()
    }

    /// The vertices, in the order they were added.
    pub fn vertices(&self) -> impl Iterator<Item = &T> {
        self.store.keys()
    }

    /// The vertices, each with the vertices its edges lead to, in the order they were added.
    pub fn iter(&self) -> impl Iterator<Item = (&T, &IndexSet<T>)> {
        self.store.iter()
    }

    /// Adds an edge that leads one way, and its vertices if they are new.
    /// Returns `false` if the graph already had this edge.
    pub fn add_directed_edge(&mut self, from: T, to: T) -> bool
    where
        T: Clone,
    {
        let is_new = self.store.entry(from).or_default().insert(to.clone());
        self.store.entry(to).or_default();
        is_new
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

    /// Removes an edge that leads one way; its vertices stay in the graph, and the other
    /// edges keep their order. Returns `false` if the graph had no such edge.
    pub fn remove_directed_edge<Q>(&mut self, from: &Q, to: &Q) -> bool
    where
        T: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.store
            .get_mut(from)
            .is_some_and(|adjacent| adjacent.shift_remove(to))
    }

    /// Removes an edge in both directions; its vertices stay in the graph.
    /// Returns `false` if the graph had this edge in neither direction.
    pub fn remove_undirected_edge<Q>(&mut self, a: &Q, b: &Q) -> bool
    where
        T: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        let forward = self.remove_directed_edge(a, b);
        let backward = self.remove_directed_edge(b, a);
        forward || backward
    }

    pub fn is_empty(&self) -> bool {
        self.store.is_empty()
    }

    /// The vertices the edges of a vertex lead to, in the order the edges were added,
    /// or `None` if the graph has no such vertex.
    ///
    /// The vertex may be given in any borrowed form of its type, the way a key of a `HashMap` is:
    /// a graph of `String`s is asked with a `&str`.
    pub fn neighbors<Q>(&self, vertex: &Q) -> Option<&IndexSet<T>>
    where
        T: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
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
        assert_eq!(graph.neighbors(&1), Some(&IndexSet::from([2])));
        assert!(!graph.neighbors(&2).is_some_and(|adj| adj.contains(&1)));
    }

    #[test]
    fn unweighted_graph_vertex_count_includes_edge_targets() {
        let mut graph = UnweightedGraph::new();
        graph.add_directed_edge(1, 2);
        assert_eq!(graph.vertex_count(), 2);
        assert_eq!(graph.neighbors(&2), Some(&IndexSet::new()));
    }

    #[test]
    fn unweighted_graph_remove_directed_edge() {
        let mut graph = UnweightedGraph::new();
        graph.add_undirected_edge(1, 2);
        assert!(graph.remove_directed_edge(&1, &2));
        assert!(!graph.remove_directed_edge(&1, &2));
        assert_eq!(graph.neighbors(&1), Some(&IndexSet::new()));
        assert_eq!(graph.neighbors(&2), Some(&IndexSet::from([1])));
        assert!(!graph.remove_directed_edge(&3, &1));
    }

    #[test]
    fn unweighted_graph_remove_undirected_edge() {
        let mut graph = UnweightedGraph::new();
        graph.add_undirected_edge(1, 2);
        graph.add_directed_edge(2, 3);
        assert!(graph.remove_undirected_edge(&2, &1));
        assert!(!graph.remove_undirected_edge(&1, &2));
        assert_eq!(graph.neighbors(&2), Some(&IndexSet::from([3])));
        assert!(graph.remove_undirected_edge(&3, &2));
        assert_eq!(graph.vertex_count(), 3);
    }

    #[test]
    fn unweighted_graph_keeps_the_order_of_adding() {
        let mut graph = UnweightedGraph::new();
        for to in [5, 3, 9, 1] {
            graph.add_directed_edge(7, to);
        }
        let neighbors = |graph: &UnweightedGraph<i32>| {
            let adjacent = graph.neighbors(&7).into_iter().flatten();
            adjacent.copied().collect::<Vec<_>>()
        };
        assert_eq!(
            graph.vertices().copied().collect::<Vec<_>>(),
            [7, 5, 3, 9, 1]
        );
        assert_eq!(neighbors(&graph), [5, 3, 9, 1]);
        graph.remove_directed_edge(&7, &3);
        assert_eq!(neighbors(&graph), [5, 9, 1]);
    }

    #[test]
    fn unweighted_graph_of_strings_is_asked_with_str() {
        let mut graph = UnweightedGraph::new();
        graph.add_directed_edge("a".to_string(), "b".to_string());
        assert!(graph.neighbors("a").is_some_and(|adj| adj.contains("b")));
        assert!(graph.neighbors("c").is_none());
        let mut vertices = graph.vertices().collect::<Vec<_>>();
        vertices.sort();
        assert_eq!(vertices, ["a", "b"]);
    }

    #[test]
    fn unweighted_graph_add_undirected_edge() {
        let mut graph = UnweightedGraph::new();
        assert!(graph.add_undirected_edge(1, 2));
        assert_eq!(graph.neighbors(&1), Some(&IndexSet::from([2])));
        assert_eq!(graph.neighbors(&2), Some(&IndexSet::from([1])));
        assert_eq!(graph.vertex_count(), 2);
    }
}

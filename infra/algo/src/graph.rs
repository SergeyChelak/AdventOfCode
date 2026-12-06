use std::{
    borrow::Borrow,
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

    /// The vertices, in no particular order.
    pub fn vertices(&self) -> impl Iterator<Item = &T> {
        self.store.keys()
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

    /// Removes an edge that leads one way; its vertices stay in the graph.
    /// Returns `false` if the graph had no such edge.
    pub fn remove_directed_edge<Q>(&mut self, from: &Q, to: &Q) -> bool
    where
        T: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.store
            .get_mut(from)
            .is_some_and(|adjacent| adjacent.remove(to))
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

    /// The vertices the edges of a vertex lead to, or `None` if the graph has no such vertex.
    ///
    /// The vertex may be given in any borrowed form of its type, the way a key of a `HashMap` is:
    /// a graph of `String`s is asked with a `&str`.
    pub fn neighbors<Q>(&self, vertex: &Q) -> Option<&HashSet<T>>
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
    fn unweighted_graph_remove_directed_edge() {
        let mut graph = UnweightedGraph::new();
        graph.add_undirected_edge(1, 2);
        assert!(graph.remove_directed_edge(&1, &2));
        assert!(!graph.remove_directed_edge(&1, &2));
        assert_eq!(graph.neighbors(&1), Some(&HashSet::new()));
        assert_eq!(graph.neighbors(&2), Some(&HashSet::from([1])));
        assert!(!graph.remove_directed_edge(&3, &1));
    }

    #[test]
    fn unweighted_graph_remove_undirected_edge() {
        let mut graph = UnweightedGraph::new();
        graph.add_undirected_edge(1, 2);
        graph.add_directed_edge(2, 3);
        assert!(graph.remove_undirected_edge(&2, &1));
        assert!(!graph.remove_undirected_edge(&1, &2));
        assert_eq!(graph.neighbors(&2), Some(&HashSet::from([3])));
        assert!(graph.remove_undirected_edge(&3, &2));
        assert_eq!(graph.vertex_count(), 3);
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
        assert_eq!(graph.neighbors(&1), Some(&HashSet::from([2])));
        assert_eq!(graph.neighbors(&2), Some(&HashSet::from([1])));
        assert_eq!(graph.vertex_count(), 2);
    }
}

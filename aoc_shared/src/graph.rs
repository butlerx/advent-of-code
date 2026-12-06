use std::{
    collections::{HashMap, HashSet, VecDeque},
    hash::Hash,
};

#[derive(Debug, Clone)]
pub struct Graph<T> {
    edges: HashMap<T, HashSet<T>>,
}

impl<T> Default for Graph<T> {
    fn default() -> Self {
        Self {
            edges: HashMap::new(),
        }
    }
}

impl<T: Hash + Eq + Copy> FromIterator<(T, T)> for Graph<T> {
    fn from_iter<I: IntoIterator<Item = (T, T)>>(iter: I) -> Self {
        iter.into_iter().fold(Self::default(), |mut graph, (a, b)| {
            graph.add_edge(a, b);
            graph
        })
    }
}

impl<T: Hash + Eq + Copy> Graph<T> {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_edge(&mut self, a: T, b: T) {
        self.edges.entry(a).or_default().insert(b);
        self.edges.entry(b).or_default().insert(a);
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.edges.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.edges.is_empty()
    }

    #[must_use]
    pub fn contains(&self, node: T) -> bool {
        self.edges.contains_key(&node)
    }

    pub fn nodes(&self) -> impl Iterator<Item = T> + '_ {
        self.edges.keys().copied()
    }

    pub fn neighbours(&self, node: T) -> impl Iterator<Item = T> + '_ {
        self.edges.get(&node).into_iter().flatten().copied()
    }

    #[must_use]
    pub fn degree(&self, node: T) -> usize {
        self.edges.get(&node).map_or(0, HashSet::len)
    }

    #[must_use]
    pub fn without(&self, removed: &HashSet<T>) -> Self {
        let edges = self
            .edges
            .iter()
            .filter(|(node, _)| !removed.contains(node))
            .map(|(&node, ns)| (node, ns.difference(removed).copied().collect()))
            .collect();
        Self { edges }
    }

    #[must_use]
    pub fn bfs(&self, start: T) -> HashMap<T, i64> {
        let mut dist = HashMap::from([(start, 0)]);
        let mut queue = VecDeque::from([start]);

        while let Some(node) = queue.pop_front() {
            let d = dist[&node];
            for next in self.neighbours(node) {
                dist.entry(next).or_insert_with(|| {
                    queue.push_back(next);
                    d + 1
                });
            }
        }
        dist
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_from_iter_adds_both_directions() {
        let graph: Graph<i32> = [(1, 2), (2, 3)].into_iter().collect();
        assert_eq!(graph.len(), 3);
        assert_eq!(graph.degree(1), 1);
        assert_eq!(graph.degree(2), 2);
        assert!(graph.neighbours(3).eq([2]));
    }

    #[test]
    fn test_missing_node() {
        let graph: Graph<i32> = [(1, 2)].into_iter().collect();
        assert!(!graph.contains(9));
        assert_eq!(graph.degree(9), 0);
        assert_eq!(graph.neighbours(9).count(), 0);
    }

    #[test]
    fn test_without() {
        let graph: Graph<i32> = [(1, 2), (2, 3), (3, 1)].into_iter().collect();
        let smaller = graph.without(&HashSet::from([3]));
        assert_eq!(smaller.len(), 2);
        assert!(!smaller.contains(3));
        assert_eq!(smaller.degree(1), 1);
        assert_eq!(smaller.degree(2), 1);
    }

    #[test]
    fn test_bfs_distances() {
        let graph: Graph<i32> = [(1, 2), (2, 3), (3, 4), (1, 5)].into_iter().collect();
        let dist = graph.bfs(1);
        assert_eq!(dist[&1], 0);
        assert_eq!(dist[&2], 1);
        assert_eq!(dist[&5], 1);
        assert_eq!(dist[&4], 3);
    }

    #[test]
    fn test_bfs_unreachable() {
        let graph: Graph<i32> = [(1, 2), (3, 4)].into_iter().collect();
        let dist = graph.bfs(1);
        assert_eq!(dist.len(), 2);
        assert!(!dist.contains_key(&3));
    }

    #[test]
    fn test_str_nodes() {
        let graph: Graph<&str> = [("a", "b"), ("b", "c")].into_iter().collect();
        assert_eq!(graph.bfs("a")[&"c"], 2);
    }
}

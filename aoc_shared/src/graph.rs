use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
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
    pub fn has_edge(&self, a: T, b: T) -> bool {
        self.edges.get(&a).is_some_and(|ns| ns.contains(&b))
    }

    #[must_use]
    pub fn reachable(&self, start: T) -> HashSet<T> {
        self.bfs(start).into_keys().collect()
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

pub fn distances_to<I>(
    size: usize,
    transitions: impl Fn(usize) -> I,
    goals: impl IntoIterator<Item = usize>,
) -> Vec<Option<usize>>
where
    I: IntoIterator<Item = usize>,
{
    let mut offsets = vec![0; size + 1];
    (0..size)
        .flat_map(&transitions)
        .for_each(|t| offsets[t + 1] += 1);
    (0..size).for_each(|i| offsets[i + 1] += offsets[i]);
    let mut fill = offsets.clone();
    let mut sources = vec![0; offsets[size]];
    (0..size)
        .flat_map(|s| transitions(s).into_iter().map(move |t| (s, t)))
        .for_each(|(s, t)| {
            sources[fill[t]] = s;
            fill[t] += 1;
        });
    let mut dist = vec![None; size];
    let mut queue: VecDeque<usize> = goals.into_iter().collect();
    for &g in &queue {
        dist[g] = Some(0);
    }
    while let Some(s) = queue.pop_front() {
        let d = dist[s].map(|d| d + 1);
        for &prev in &sources[offsets[s]..offsets[s + 1]] {
            if dist[prev].is_none() {
                dist[prev] = d;
                queue.push_back(prev);
            }
        }
    }
    dist
}

pub fn astar<T, I>(
    start: T,
    mut neighbours: impl FnMut(&T) -> I,
    mut heuristic: impl FnMut(&T) -> Option<usize>,
    mut is_goal: impl FnMut(&T) -> bool,
) -> Option<usize>
where
    T: Hash + Eq + Ord + Clone,
    I: IntoIterator<Item = T>,
{
    let mut best = HashMap::from([(start.clone(), 0)]);
    let mut queue = BinaryHeap::from([Reverse((heuristic(&start)?, 0, start))]);
    while let Some(Reverse((_, cost, node))) = queue.pop() {
        if best.get(&node) != Some(&cost) {
            continue;
        }
        if is_goal(&node) {
            return Some(cost);
        }
        for next in neighbours(&node) {
            if best.get(&next).is_some_and(|&c| c <= cost + 1) {
                continue;
            }
            if let Some(h) = heuristic(&next) {
                best.insert(next.clone(), cost + 1);
                queue.push(Reverse((cost + 1 + h, cost + 1, next)));
            }
        }
    }
    None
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

    #[test]
    fn test_has_edge() {
        let graph: Graph<i32> = [(1, 2), (2, 3)].into_iter().collect();
        assert!(graph.has_edge(1, 2));
        assert!(graph.has_edge(2, 1));
        assert!(!graph.has_edge(1, 3));
        assert!(!graph.has_edge(9, 1));
    }

    #[test]
    fn test_reachable() {
        let graph: Graph<i32> = [(1, 2), (2, 3), (4, 5)].into_iter().collect();
        assert_eq!(graph.reachable(1), HashSet::from([1, 2, 3]));
        assert_eq!(graph.reachable(5), HashSet::from([4, 5]));
    }

    #[test]
    fn test_distances_to_follows_edges_backwards() {
        let dist = distances_to(5, |s| if s < 4 { vec![s + 1] } else { vec![] }, [4]);
        assert_eq!(dist, vec![Some(4), Some(3), Some(2), Some(1), Some(0)]);
    }

    #[test]
    fn test_distances_to_multiple_goals() {
        let dist = distances_to(5, |s| [(s + 1) % 5], [2, 4]);
        assert_eq!(dist, vec![Some(2), Some(1), Some(0), Some(1), Some(0)]);
    }

    #[test]
    fn test_distances_to_unreachable() {
        let dist = distances_to(3, |s| [s], [0]);
        assert_eq!(dist, vec![Some(0), None, None]);
    }

    #[test]
    fn test_astar_shortest_path() {
        let cost = astar(
            0,
            |&n: &i32| [n + 1, n * 2],
            |&n| (n <= 20).then_some(0),
            |&n| n == 20,
        );
        assert_eq!(cost, Some(6));
    }

    #[test]
    fn test_astar_zero_heuristic_matches_bfs() {
        let graph: Graph<i32> = [(1, 2), (2, 3), (3, 4), (1, 5), (5, 4)]
            .into_iter()
            .collect();
        let cost = astar(
            1,
            |&n| graph.neighbours(n).collect::<Vec<_>>(),
            |_| Some(0),
            |&n| n == 4,
        );
        assert_eq!(cost, Some(2));
    }

    #[test]
    fn test_astar_prunes_dead_states() {
        let cost = astar(
            0,
            |&n: &i32| [n + 1, n + 2],
            |&n| (n != 1 && n < 5).then_some(0),
            |&n| n == 1,
        );
        assert_eq!(cost, None);
    }

    #[test]
    fn test_astar_unreachable_start() {
        assert_eq!(astar(0, |&n: &i32| [n + 1], |_| None, |_| true), None);
    }
}

#![warn(clippy::pedantic, clippy::perf)]
use std::{
    collections::{HashMap, VecDeque},
    iter::successors,
};

static INPUT_TXT: &str = include_str!("../../input/25.txt");

fn main() {
    println!("Part 1: {}", part_1(INPUT_TXT));
}

type Flow = HashMap<(usize, usize), i32>;

fn parse_input(input: &str) -> Vec<Vec<usize>> {
    let pairs: Vec<(&str, &str)> = input
        .trim()
        .lines()
        .flat_map(|l| {
            let (a, rest) = l.split_once(": ").expect("valid puzzle input");
            rest.split_whitespace().map(move |b| (a, b))
        })
        .collect();

    let ids = pairs
        .iter()
        .flat_map(|&(a, b)| [a, b])
        .fold(HashMap::new(), |mut ids, name| {
            let next = ids.len();
            ids.entry(name).or_insert(next);
            ids
        });

    pairs.iter().map(|(a, b)| (ids[a], ids[b])).fold(
        vec![Vec::new(); ids.len()],
        |mut adj, (a, b)| {
            adj[a].push(b);
            adj[b].push(a);
            adj
        },
    )
}

fn residual_bfs(adj: &[Vec<usize>], flow: &Flow, source: usize) -> Vec<Option<usize>> {
    let mut parent = vec![None; adj.len()];
    parent[source] = Some(source);
    let mut todo = VecDeque::from([source]);
    while let Some(u) = todo.pop_front() {
        for &v in &adj[u] {
            if parent[v].is_none() && flow.get(&(u, v)).copied().unwrap_or(0) < 1 {
                parent[v] = Some(u);
                todo.push_back(v);
            }
        }
    }
    parent
}

fn augment(adj: &[Vec<usize>], flow: Flow, source: usize, sink: usize) -> Option<Flow> {
    let parent = residual_bfs(adj, &flow, source);
    parent[sink]?;
    let path = successors(Some(sink), |&v| (v != source).then(|| parent[v]).flatten());
    Some(
        path.clone()
            .skip(1)
            .zip(path)
            .fold(flow, |mut flow, (u, v)| {
                *flow.entry((u, v)).or_insert(0) += 1;
                *flow.entry((v, u)).or_insert(0) -= 1;
                flow
            }),
    )
}

fn three_cut_side(adj: &[Vec<usize>], source: usize, sink: usize) -> Option<usize> {
    let flow = (0..3).try_fold(Flow::new(), |flow, _| augment(adj, flow, source, sink))?;
    let parent = residual_bfs(adj, &flow, source);
    parent[sink]
        .is_none()
        .then(|| parent.iter().flatten().count())
}

fn part_1(input: &str) -> usize {
    let adj = parse_input(input);
    (1..adj.len())
        .find_map(|sink| three_cut_side(&adj, 0, sink))
        .map(|size| size * (adj.len() - size))
        .expect("graph has a 3-edge cut")
}

#[cfg(test)]
mod tests {
    use super::*;
    static INPUT: &str = "jqt: rhn xhk nvd
rsh: frs pzl lsr
xhk: hfx
cmg: qnr nvd lhk bvb
rhn: xhk bvb hfx
bvb: xhk hfx
pzl: lsr hfx nvd
qnr: nvd
ntq: jqt hfx bvb xhk
nvd: lhk
lsr: lhk
rzs: qnr cmg lsr rsh
frs: qnr lhk lsr";

    #[test]
    fn test_part_1() {
        assert_eq!(part_1(INPUT), 54);
        assert_eq!(part_1(INPUT_TXT), 559_143);
    }
}

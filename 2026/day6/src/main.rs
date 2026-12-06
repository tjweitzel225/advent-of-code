use std::collections::HashMap;

const TEXT: &str = include_str!("./input.txt");

type AdjacencyList = HashMap<u32, Vec<u32>>;

fn parse_line(ln: &str) -> (u32, Vec<u32>) {
    let mut iter = ln.split('-');
    let id: u32 = iter
        .next()
        .and_then(|s| s.parse::<u32>().ok())
        .expect("Line format is ID-N,N,N");
    let neighbors = iter
        .next()
        .expect("Line format is ID-N,N,N")
        .split(',')
        .filter_map(|neighbor| neighbor.parse().ok())
        .collect();
    (id, neighbors)
}

fn build_adjacency_list(input: &str) -> AdjacencyList {
    let mut adj: AdjacencyList = HashMap::new();
    for (id, neighbors) in input.lines().map(parse_line) {
        for &n in &neighbors {
            adj.entry(n).or_default().push(id);
        }
        adj.entry(id).or_default().extend(neighbors);
    }
    adj
}

fn shed_border(adj: &mut AdjacencyList) {
    let border_ids: Vec<_> = adj
        .iter()
        .filter_map(|(&id, neighbors)| (neighbors.len() < 4).then_some(id))
        .collect();
    for neighbors in adj.values_mut() {
        neighbors.retain(|n| !border_ids.contains(&n));
    }
    for id in border_ids {
        adj.remove(&id);
    }
}

fn find_center(mut adj: AdjacencyList) -> u32 {
    while adj.len() > 1 {
        shed_border(&mut adj);
    }
    adj.into_keys().next().unwrap()
}

fn main() {
    let part1 = build_adjacency_list(TEXT);
    println!("Part 1 | Center Id: {}", find_center(part1));
}

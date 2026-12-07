use std::collections::{HashMap, HashSet, VecDeque};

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

fn hops_between(adj: &AdjacencyList, a: u32, b: u32) -> Option<u32> {
    let mut queue = VecDeque::from([(a, 0)]);
    let mut seen = HashSet::from([a]);
    while let Some((node, distance_from_a)) = queue.pop_front() {
        seen.insert(node);
        let dist = distance_from_a + 1;
        let neighbors = adj.get(&node)?;
        if neighbors.contains(&b) {
            return Some(dist);
        };
        for &n in neighbors.iter() {
            if seen.insert(n) {
                queue.push_back((n, dist));
            }
        }
    }
    None
}

fn l1_distance((x1, y1): (i32, i32), (x2, y2): (i32, i32)) -> u32 {
    y2.abs_diff(y1) + x2.abs_diff(x1)
}

fn trilaterate(adj: AdjacencyList) -> Vec<(i32, i32)> {
    let (d1, d2, d3) = (
        hops_between(&adj, 1, 2026).unwrap(),
        hops_between(&adj, 2, 2026).unwrap(),
        hops_between(&adj, 3, 2026).unwrap(),
    );
    let d1 = d1 as i32;
    let (p1, p2, p3) = ((47, 30), (29, 59), (56, 35));
    let all_points_d1_from_1 = (-d1..=d1).flat_map(move |dx| {
        let r = d1 - dx.abs();
        [r, -r].into_iter().map(move |dy| (p1.0 + dx, p1.1 + dy))
    });
    // Check all coords that are d1 from 1. If they're also d2 from 2 and d3 from 3, we found 2026.
    let candidate_coords_2026: Vec<_> = all_points_d1_from_1
        .filter(|&(x, y)| l1_distance((x, y), p2) == d2 && l1_distance((x, y), p3) == d3)
        .collect();
    candidate_coords_2026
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
    let adj = build_adjacency_list(TEXT);
    let part1 = find_center(adj.clone());
    println!("Part 1 | Center Id: {}", part1);

    let part2 = trilaterate(adj);
    println!("Part 2 | Coords: {:?}", part2);
}

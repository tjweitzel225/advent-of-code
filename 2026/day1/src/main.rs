/// As is typical, I'm doing some extra unnecessary stuff to try things out.
/// Here I'm over-generalizing by implementing several generic helper function.
/// This is to get practice with
/// A - the type system (impl Iterator, trait bounds, etc),
/// B - Decomposing the problem into reusable subcomponents
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
    hash::Hash,
};

const TEXT: &str = include_str!("./input.txt");

fn counts<T: Hash + Eq>(iter: impl IntoIterator<Item = T>) -> HashMap<T, usize> {
    iter.into_iter().fold(HashMap::new(), |mut map, item| {
        map.entry(item).and_modify(|count| *count += 1).or_insert(1);
        map
    })
}

fn k_smallest<T: Ord>(k: usize, entries: impl IntoIterator<Item = T>) -> impl Iterator<Item = T> {
    let mut heap = BinaryHeap::new();
    for entry in entries {
        heap.push(entry);
        if heap.len() > k {
            heap.pop();
        }
    }
    heap.into_iter()
}

fn k_least_frequent<T: Ord + Hash>(
    k: usize,
    iter: impl IntoIterator<Item = T>,
) -> impl Iterator<Item = T> {
    let counts = counts(iter).into_iter();
    let flipped = counts.map(|(item, count)| (count, item)); // k_smallest will sort entry 0
    k_smallest(k, flipped).map(|(_count, item)| item)
}

fn k_most_frequent<T: Ord + Hash>(
    k: usize,
    iter: impl IntoIterator<Item = T>,
) -> impl Iterator<Item = T> {
    let counts = counts(iter).into_iter();
    let flipped = counts.map(|(item, count)| (Reverse(count), item)); // k_smallest will sort entry 0 -- Reverse it to get most frequent
    k_smallest(k, flipped).map(|(_count, item)| item)
}

fn parse<'a>(iter: impl Iterator<Item = &'a str>) -> impl Iterator<Item = u32> {
    iter.map(|ln| {
        ln.parse::<u32>()
            .expect("Input IDs should be parseable as ints")
    })
}
fn main() {
    let most_frequent_3 = k_most_frequent(3, TEXT.lines());
    let part1: u32 = parse(most_frequent_3).product();
    println!("Part 1 | {part1}");

    let least_frequent_3 = k_least_frequent(3, TEXT.lines());
    let part2: u32 = parse(least_frequent_3).product();
    println!("Part 2 | {part2}");
}

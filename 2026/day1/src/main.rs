use std::collections::HashMap;

const TEXT: &str = include_str!("./input.txt");

fn main() {
    let mut id_counts: Vec<(&str, u32)> = TEXT
        .lines()
        .fold(HashMap::new(), |mut map, ln| {
            map.entry(ln).and_modify(|count| *count += 1).or_insert(1);
            map
        })
        .into_iter()
        .collect();
    id_counts.sort_unstable_by_key(|&(_, count)| std::cmp::Reverse(count));

    let product_of_top_3: u32 = id_counts
        .iter()
        .map(|(id, _)| id.parse::<u32>().expect("IDs should be valid ints"))
        .take(3)
        .product();
    println!("Part 1 | {product_of_top_3}");

    let product_of_bottom_3: u32 = id_counts
        .iter()
        .rev()
        .map(|(id, _)| id.parse::<u32>().expect("IDs should be valid ints"))
        .take(3)
        .product();
    println!("Part 2 | {product_of_bottom_3}");
}

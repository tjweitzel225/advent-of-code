const TEXT: &[u8] = include_bytes!("./input.txt").trim_ascii_end();
const N: i32 = 6;

// Distance table
//   R O Y G B V
// R 6 1 2 3 4 5
// O 5 6 1 2 3 4
// Y 4 5 6 1 2 3
// G 3 4 5 6 1 2
// B 2 3 4 5 6 1
// V 1 2 3 4 5 6
// Encode this as (second - first - 1) % N + 1

fn flag_idx(f: &u8) -> i32 {
    match f {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => unreachable!(),
    }
}

fn traverse(flags: &[u8]) -> u32 {
    let first_trip = &[b'r', flags[0]];
    let trips = std::iter::once(first_trip).chain(flags.array_windows());
    trips.fold(0, |distance, [a, b]| {
        let d = (flag_idx(b) - flag_idx(a) - 1).rem_euclid(N) + 1;
        distance + d as u32
    })
}

fn main() {
    let total = traverse(TEXT);
    println!("Part 1 | {total}");

    let mut vec = TEXT.to_vec();
    vec.sort_unstable_by_key(|f| {
        let score = if *f == b'r' { 6 } else { flag_idx(f) };
        std::cmp::Reverse(score)
    });
    let total = traverse(&vec);
    println!("Part 2 | {total}")
}

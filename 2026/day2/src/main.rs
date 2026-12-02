const TEXT: &[u8] = include_bytes!("./input.txt").trim_ascii_end();
const N: i32 = TEXT.len() as i32;

// Distance table
//   R O Y G B V
// R 6 1 2 3 4 5
// O 5 6 1 2 3 4
// Y 4 5 6 1 2 3
// G 3 4 5 6 1 2
// B 2 3 4 5 6 1
// V 1 2 3 4 5 6
// Encode this as (second - first - 1) % N + 1

fn main() {
    let first_trip = &[b'r', TEXT[0]];
    let trips = std::iter::once(first_trip).chain(TEXT.array_windows());
    let total = trips.fold(0, |distance, [a, b]| {
        let flag_idx = |f: &u8| -> i32 {
            match f {
                b'r' => 0,
                b'o' => 1,
                b'y' => 2,
                b'g' => 3,
                b'b' => 4,
                b'v' => 5,
                _ => unreachable!(),
            }
        };
        let d = (flag_idx(b) - flag_idx(a) - 1).rem_euclid(N) + 1;
        distance + d
    });
    println!("Part 1 | {total}");
}

/// I'm going a little overkill to avoid any heap allocations -- as a game, for the hell of it.
/// That's the only reason I'm not using Strings here.
use std::io::{Cursor, Write};

const INPUT: &str = include_str!("./input.txt").trim_ascii_end();

fn is_invalid_part1(id: &[u8]) -> bool {
    let len = id.len();
    let fits = len.is_multiple_of(2);
    let matches_and_repeats = |i| id[i] == id[0] && id[i..] == id[..i];
    fits && (1..len).any(matches_and_repeats)
}

fn is_invalid_part2(id: &[u8]) -> bool {
    let len = id.len();
    (1..len).any(|i| {
        let fits = || len.is_multiple_of(i);
        let matches_first_digit = || id[i] == id[0];
        let repeats = || id.chunks_exact(i).all(|chunk| chunk == &id[..i]);
        fits() && matches_first_digit() && repeats()
    })
}

fn add_invalid_ids(input: &str, invalidator: impl Fn(&[u8]) -> bool) -> u64 {
    let mut buf = [0u8; 20]; // u64 has max of 20 decimal digits
    let mut cur = Cursor::new(&mut buf[..]);
    let mut check_invalid = |id| {
        write!(cur, "{id}").expect("Buffer has space for 20 decimal digits, the max u64.");
        let len = cur.position() as usize;
        cur.set_position(0);
        invalidator(&cur.get_ref()[..len])
    };

    input
        .split(',')
        .flat_map(|s| {
            let (a, b) = s
                .split_once('-')
                .expect("Input format is the literal 'a-b'.");
            let (a, b): (u64, u64) = (
                a.parse().expect("Integer can fit in u64."),
                b.parse().expect("Integer can fit in u64."),
            );
            a..=b
        })
        .filter(|&id| check_invalid(id))
        .sum()
}

fn main() {
    println!("Part 1 | Sum: {}", add_invalid_ids(INPUT, is_invalid_part1));
    println!("Part 2 | Sum: {}", add_invalid_ids(INPUT, is_invalid_part2));
}

#[cfg(test)]
mod test {
    use super::{add_invalid_ids, is_invalid_part1, is_invalid_part2};

    #[test]
    fn part1() {
        /*
            11-22 has two invalid IDs, 11 and 22.
            95-115 has one invalid ID, 99.
            998-1012 has one invalid ID, 1010.
            1188511880-1188511890 has one invalid ID, 1188511885.
            222220-222224 has one invalid ID, 222222.
            1698522-1698528 contains no invalid IDs.
            446443-446449 has one invalid ID, 446446.
            38593856-38593862 has one invalid ID, 38593859.
            The rest of the ranges contain no invalid IDs.
        */
        let add = |s| add_invalid_ids(s, is_invalid_part1);
        for (rng, res) in [
            ("11-22", 33),
            ("95-115", 99),
            ("998-1012", 1010),
            ("222220-222224", 222222),
            ("1698522-1698528", 0),
            ("446443-446449", 0446446),
            ("38593856-38593862", 38593859),
        ] {
            assert_eq!(add(rng), res)
        }
    }

    #[test]
    fn part2() {
        /*
            11-22 still has two invalid IDs, 11 and 22.
            95-115 now has two invalid IDs, 99 and 111.
            998-1012 now has two invalid IDs, 999 and 1010.
            1188511880-1188511890 still has one invalid ID, 1188511885.
            222220-222224 still has one invalid ID, 222222.
            1698522-1698528 still contains no invalid IDs.
            446443-446449 still has one invalid ID, 446446.
            38593856-38593862 still has one invalid ID, 38593859.
            565653-565659 now has one invalid ID, 565656.
            824824821-824824827 now has one invalid ID, 824824824.
            2121212118-2121212124 now has one invalid ID, 2121212121.
        */
        let add = |s| add_invalid_ids(s, is_invalid_part2);
        for (rng, res) in [
            ("11-22", 33),
            ("95-115", 99 + 111),
            ("998-1012", 999 + 1010),
            ("222220-222224", 222222),
            ("1698522-1698528", 0),
            ("446443-446449", 0446446),
            ("38593856-38593862", 38593859),
            ("565653-565659", 565656),
            ("824824821-824824827", 824824824),
            ("2121212118-2121212124", 2121212121),
        ] {
            assert_eq!(add(rng), res)
        }
    }
}

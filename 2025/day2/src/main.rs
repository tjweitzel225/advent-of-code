/// I'm going overkill to avoid any heap allocations -- as a game, for the hell of it.
/// That's the only reason I'm not using Strings here.
use std::io::{Cursor, Write};

const INPUT: &str = include_str!("./input.txt").trim_ascii_end();

fn is_invalid(id: &[u8]) -> bool {
    (1..id.len()).any(|i| id[i] == id[0] && id[..i] == id[i..])
}

fn add_invalid_ids(input: &str) -> u128 {
    let ids = input.split(',').flat_map(|s| {
        let (a, b) = s.split_once('-').expect("Input format is a-b");
        let (a, b): (u128, u128) = (
            a.parse().expect("Reasonably-sized integer"),
            b.parse().expect("Reasonably-sized integer"),
        );
        a..=b
    });
    let mut buf = [0u8; 39]; // u128 has max of 39 decimal digits
    let mut cur = Cursor::new(&mut buf[..]);
    ids.filter(|id| {
        write!(cur, "{}", id).expect("Buffer has space for 39 decimal digits, the max u128.");
        let len = cur.position() as usize;
        let res = is_invalid(&cur.get_ref()[..len]);
        cur.set_position(0);
        res
    })
    .sum()
}

fn main() {
    println!("Part 1 | Sum: {}", add_invalid_ids(INPUT));
}

#[cfg(test)]
mod test {
    use crate::add_invalid_ids;

    #[test]
    fn t() {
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
        assert_eq!(add_invalid_ids("11-22"), 33);
        assert_eq!(add_invalid_ids("95-115"), 99);
        assert_eq!(add_invalid_ids("998-1012"), 1010);
        assert_eq!(add_invalid_ids("222220-222224"), 222222);
        assert_eq!(add_invalid_ids("1698522-1698528"), 0);
        assert_eq!(add_invalid_ids("446443-446449"), 0446446);
        assert_eq!(add_invalid_ids("38593856-38593862"), 38593859);
    }
}

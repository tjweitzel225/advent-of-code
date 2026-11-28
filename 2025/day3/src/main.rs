const INPUT: &str = include_str!("./input.txt").trim_ascii_end();

fn first_max(s: &[u8]) -> Option<(usize, u8)> {
    let &m = s.iter().max()?;
    let p = s.iter().position(|&d| d == m)?;
    Some((p, m))
}

fn joltage(ln: &str, n_to_turn_on: usize) -> Option<u64> {
    let mut total = 0;
    let mut available = ln.as_bytes();
    for n_remaining in (0..n_to_turn_on).rev() {
        let (i, d) = first_max(&available[..available.len() - n_remaining])?;
        total = 10 * total + (d - b'0') as u64;
        available = &available[i + 1..];
    }
    Some(total)
}

fn main() {
    let a: u64 = INPUT
        .lines()
        .map(|ln| joltage(ln, 2))
        .sum::<Option<u64>>()
        .expect("Input lines should be valid.");
    println!("Part 1 | Sum = {a}.");
    let b: u64 = INPUT
        .lines()
        .map(|ln| joltage(ln, 12))
        .sum::<Option<u64>>()
        .expect("Input lines should be valid.");
    println!("Part 2 | Sum = {b}.");
}

#[cfg(test)]
mod test {
    use crate::joltage;

    /// In 987654321111111, you can make the largest joltage possible, 98, by turning on the first two batteries.
    /// In 811111111111119, you can make the largest joltage possible by turning on the batteries labeled 8 and 9, producing 89 jolts.
    /// In 234234234234278, you can make 78 by turning on the last two batteries (marked 7 and 8).
    /// In 818181911112111, the largest joltage you can produce is 92.
    #[test]
    fn test_low() {
        assert_eq!(joltage("987654321111111", 2), Some(98u64));
        assert_eq!(joltage("811111111111119", 2), Some(89));
        assert_eq!(joltage("234234234234278", 2), Some(78));
        assert_eq!(joltage("818181911112111", 2), Some(92));
        assert_eq!(
            "987654321111111\n811111111111119\n234234234234278\n818181911112111\n"
                .lines()
                .map(|ln| joltage(ln, 2))
                .sum::<Option<u64>>(),
            Some(357)
        )
    }
    ///
    /// In 987654321111111, the largest joltage can be found by turning on everything except some 1s at the end to produce 987654321111.
    /// In the digit sequence 811111111111119, the largest joltage can be found by turning on everything except some 1s, producing 811111111119.
    /// In 234234234234278, the largest joltage can be found by turning on everything except a 2 battery, a 3 battery, and another 2 battery near the start to produce 434234234278.
    /// In 818181911112111, the joltage 888911112111 is produced by turning on everything except some 1s near the front.
    #[test]
    fn test_high() {
        assert_eq!(joltage("987654321111111", 12), Some(987654321111));
        assert_eq!(joltage("811111111111119", 12), Some(811111111119));
        assert_eq!(joltage("234234234234278", 12), Some(434234234278));
        assert_eq!(joltage("818181911112111", 12), Some(888911112111));
    }
}

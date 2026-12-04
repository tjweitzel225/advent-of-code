const TEXT: &str = include_str!("./input.txt");

fn smallest_period(s: &str) -> usize {
    let b = s.as_bytes();
    let len = b.len();
    (1..=len)
        .find(|&p| {
            // Chop s into p-sized chunks, stack them.
            // Check if each column of p matches the first, ignoring ?s.
            // E.g. "abca?ca" with p = 2
            // a b
            // c a
            // ? c
            // a
            // Does not work, but p = 3
            // a b c
            // a ? c
            // a
            // Does work.
            (0..p).all(|offset| {
                let mut column = b[offset..].iter().step_by(p).filter(|&&c| c != b'?');
                let first = column.next();
                column.all(|c| Some(c) == first)
            })
        })
        .unwrap_or(len)
}

fn main() {
    let part1: usize = TEXT.lines().map(smallest_period).sum();
    println!("Part 1 | {}", part1);

    let input: String = TEXT.chars().filter(|&c| c != '\n').collect();
    let part2: usize = smallest_period(&input);
    println!("Part 2 | {}", part2);
}

#[cfg(test)]
mod test {
    use super::smallest_period;

    #[test]
    fn a() {
        let tests = [
            ("rgbrgbrgbr", 3),
            ("?rv", 2),
            ("o??v???y", 5),
            ("??bg?v??", 4),
            ("??b?????", 1),
            ("???", 1),
        ];
        for t in tests {
            assert_eq!(smallest_period(t.0), t.1)
        }
    }
}

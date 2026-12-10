const SEED: &str = "cnksbfmp";
const START: usize = 1315;
const LENGTH: usize = 16;

fn gen_password(seed: &str, start: usize, len: usize) -> String {
    let (from, to) = (start - 1, start - 1 + len);
    let mut s = seed.to_string();
    let mut extension = String::new();

    for n in 1.. {
        if s.len() >= to {
            break;
        }
        let i = n - 1;
        let e = s[i..=2 * i].chars().rev();
        extension.extend(e);
        s.push_str(&extension);
        extension.clear();
    }
    s[from..to].to_string()
}

fn main() {
    let part1 = gen_password(SEED, START, LENGTH);
    debug_assert_eq!(part1.len(), LENGTH);
    println!("Part 1 | Password: {part1}");
}

const SEED: &str = "cnksbfmp";
const START: usize = 1315;
const LENGTH: usize = 16;

/// We add n letters on step n. Hence, by step n we've added 1 + 2 + 3 + ... + n = n * (n - 1) / 2
fn letters_before_step(step: usize) -> usize {
    SEED.len() + step * (step - 1) / 2
}

/// Closed-form solution (quadratic formula) inverse of letters_before_step
fn steps_to_reach_idx(i: usize) -> usize {
    (1 + (1 + 8 * (i - SEED.len())).isqrt()) / 2
}

/// Calculate the index in the original seed corresponding to the ith character
fn reduced_idx(mut i: usize) -> usize {
    while i >= SEED.len() {
        let step = steps_to_reach_idx(i);
        let offset_in_block_n = i - letters_before_step(step);
        let nth = step - 1;
        let last_idx_of_block_n = 2 * nth;
        i = last_idx_of_block_n - offset_in_block_n;
    }
    i
}

fn gen_password(seed: &str, start: usize, password_len: usize) -> String {
    let b = seed.as_bytes();
    let x0 = start - 1;
    (x0..x0 + password_len)
        .map(|i| b[reduced_idx(i)] as char)
        .collect()
}

fn main() {
    let part1 = gen_password(SEED, START, LENGTH);
    println!("Part 1 | Password: {part1}");

    let part2 = gen_password(SEED, START + 100000000000000, LENGTH);
    println!("Part 2 | Password: {part2}");
}

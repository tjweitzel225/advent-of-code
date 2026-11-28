const INPUT: &str = include_str!("../input.txt");

fn crank_dial(position: u32, instruction: &str, count_zero_crosses: bool) -> (u32, u32) {
    let (dir, turn) = instruction.split_at(1);
    let turn: u32 = turn.parse().expect("input lines look like 'L45'");
    let (next_position, crosses) = match dir.as_bytes()[0] {
        b'R' => {
            let total = position + turn;
            (total % 100, total / 100)
        }
        b'L' => {
            let next = (position as i64 - turn as i64).rem_euclid(100) as u32;
            let crosses = if position == 0 {
                turn / 100
            } else if turn >= position {
                1 + (turn - position) / 100
            } else {
                0
            };
            (next, crosses)
        }
        _ => unreachable!("Only L and R are valid."),
    };
    let new_zeros = if count_zero_crosses {
        crosses
    } else {
        u32::from(next_position == 0)
    };
    (next_position, new_zeros)
}

fn count_zeros(count_zero_crosses: bool) -> u32 {
    let (_, n_zeros) = INPUT
        .lines()
        .fold((50_u32, 0_u32), |(position, n_zeros), line| {
            let (next_position, new_zeros) = crank_dial(position, line, count_zero_crosses);
            (next_position, n_zeros + new_zeros)
        });
    n_zeros
}

fn main() {
    println!("Part 1: {} zeros", count_zeros(false));
    println!("Part 2: {} zeros", count_zeros(true));
}

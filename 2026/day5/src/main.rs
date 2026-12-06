use std::collections::{HashSet, VecDeque};

const INPUT: &str = "[oct] [bksp] [6] [*9] [1->9] [/3] [*7] [0->9] [3]";

fn push(button: &str, display: &str) -> Option<String> {
    let mut new_display = display.to_string();
    match button.trim_matches(['[', ']']).as_bytes() {
        b"oct" => {
            let val = new_display.parse::<u64>().ok()?;
            new_display = format!("{val:o}");
        }
        b"bksp" => {
            new_display.pop()?;
            if new_display.is_empty() {
                new_display.push('0');
            }
        }
        [x] => {
            if new_display == "0" {
                new_display.clear();
            }
            let x_arr = &[*x];
            let x = str::from_utf8(x_arr).ok()?;
            new_display.push_str(x);
        }
        [b'*', x] => {
            let x = (x - b'0') as u64;
            let val = x * new_display.parse::<u64>().ok()?;
            new_display = val.to_string();
        }
        [b'/', x] => {
            let x = (x - b'0') as u64;
            let val = new_display.parse::<u64>().ok()? / x;
            new_display = val.to_string();
        }
        [x, b'-', b'>', y] => {
            let arrs = (&[*x], &[*y]);
            let (x, y) = (str::from_utf8(arrs.0).ok()?, str::from_utf8(arrs.1).ok()?);
            new_display = new_display.replace(&x, &y);
        }
        _ => unreachable!(),
    }
    Some(new_display)
}

fn all_reachable(part1: bool) -> u64 {
    let available_buttons: Vec<&str> = INPUT.split_whitespace().collect();
    let mut seen = HashSet::new();
    let mut queue = VecDeque::from([("0".to_string(), 0)]); // (display, # buttons pressed)
    while let Some((display, n_buttons_pressed)) = queue.pop_back() {
        if display.len() > 4 || seen.contains(&display) || part1 && n_buttons_pressed > 3 {
            continue;
        }
        seen.insert(display.clone());
        for button in &available_buttons {
            if let Some(new_display) = push(button, &display) {
                queue.push_front((new_display, n_buttons_pressed + 1));
            }
        }
    }
    seen.iter().map(|s| s.parse::<u64>().unwrap()).sum()
}

fn main() {
    let part1 = all_reachable(true);
    println!("Part 1 | {part1}");

    let part2 = all_reachable(false);
    println!("Part 2 | {part2}");
}

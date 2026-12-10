use std::collections::HashMap;

const TEXT: &str = include_str!("./input.txt");

type Pos = (i32, i32);

enum Location {
    At(Pos),
    From(Pos, String),
    Between(String, String),
}

struct State {
    name: String,
    loc: Location,
}

fn parse_line(ln: &str) -> Option<State> {
    let mut words = ln.split_whitespace();
    let name = words.next()?.to_string();
    let loc = if ln.contains(" at ") {
        let p = words
            .last()?
            .split_once(',')
            .and_then(|(x, y)| x.parse().ok().zip(y.parse().ok()))?;
        Location::At(p)
    } else if ln.contains(" from ") {
        let vector = words
            .nth(1)?
            .split_once(',')
            .and_then(|(x, y)| x.parse().ok().zip(y.parse().ok()))?;
        let other = words.last()?.to_string();
        Location::From(vector, other)
    } else if ln.contains(" between ") {
        let (b, a) = (
            words.nth_back(0)?.to_string(),
            words.nth_back(1)?.to_string(),
        );
        Location::Between(a, b)
    } else {
        return None;
    };
    Some(State { name, loc })
}

fn update<'a>(known: &mut HashMap<&'a str, Pos>, states: &'a [State]) {
    for s in states {
        let State { name, loc } = s;
        let name = name.as_str();
        match loc {
            Location::At(p) => {
                known.insert(&name, *p);
            }
            Location::From(dp, other) => match (known.get(name), known.get(other.as_str())) {
                (None, Some(other_pos)) => {
                    known.insert(&name, (other_pos.0 + dp.0, other_pos.1 + dp.1));
                }
                (Some(pos), None) => {
                    known.insert(&other, (pos.0 - dp.0, pos.1 - dp.1));
                }
                _ => {}
            },
            Location::Between(a, b) => match (
                known.get(name),
                known.get(a.as_str()),
                known.get(b.as_str()),
            ) {
                (None, Some(&a_pos), Some(&b_pos)) => {
                    let pos = ((a_pos.0 + b_pos.0) / 2, (a_pos.1 + b_pos.1) / 2);
                    known.insert(name, pos);
                }
                (Some(&pos), Some(&a_pos), None) => {
                    let b_pos = (2 * pos.0 - a_pos.0, 2 * pos.1 - a_pos.1);
                    known.insert(&b, b_pos);
                }
                (Some(&pos), None, Some(&b_pos)) => {
                    let a_pos = (2 * pos.0 - b_pos.0, 2 * pos.1 - b_pos.1);
                    known.insert(&a, a_pos);
                }
                _ => {}
            },
        }
    }
}

fn solve(states: &[State]) -> HashMap<&str, Pos> {
    let mut known = HashMap::new();
    loop {
        let before = known.len();
        update(&mut known, states);
        if known.len() == before {
            return known;
        }
    }
}

fn main() {
    let states: Vec<_> = TEXT.lines().filter_map(parse_line).collect();
    let positions = solve(&states);

    let part1 = positions.get("SHOVEL");
    println!("Part 1 | Shovel is at {:?}", part1);
}

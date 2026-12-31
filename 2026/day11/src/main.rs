use std::{ops::Range as StdRange, str::FromStr};
type Range = StdRange<i64>;

const TEXT: &str = include_str!("./input.txt").trim_ascii_end();

enum Operation {
    Add(i64),
    SubtractFrom(i64),
}

impl Operation {
    fn apply(&self, acc: i64) -> i64 {
        match self {
            Operation::Add(x) => acc + x,
            Operation::SubtractFrom(x) => x - acc,
        }
    }
    fn preimage(&self, range: &Range) -> Range {
        match self {
            Operation::Add(x) => (range.start - x)..(range.end - x),
            Operation::SubtractFrom(x) => (x - range.end + 1)..(x - range.start + 1),
        }
    }
}

struct Instruction {
    op: Operation,
    domain: Range,
}

impl FromStr for Instruction {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parse = |s: &str| s.parse::<i64>().map_err(|_| ());
        let words: Vec<_> = s.split_ascii_whitespace().skip(2).collect();
        let (op, domain) = match words.as_slice() {
            ["acc", "+", x, rest @ ..] => (Operation::Add(parse(x)?), rest),
            [x, "-", "acc", rest @ ..] => (Operation::SubtractFrom(parse(x)?), rest),
            _ => return Err(()),
        };
        let domain = match domain {
            [] => i64::MIN..i64::MAX,
            ["if", "acc", "<", x] => i64::MIN..parse(x)?,
            ["if", "acc", ">", x] => parse(x)? + 1..i64::MAX,
            _ => return Err(()),
        };
        Ok(Instruction { op, domain })
    }
}

impl Instruction {
    fn step(&self, acc: i64) -> i64 {
        if self.domain.contains(&acc) {
            self.op.apply(acc)
        } else {
            acc
        }
    }
}

fn merge_ranges(mut ranges: Vec<Range>) -> Vec<Range> {
    ranges.retain(|r| r.start <= r.end);
    ranges.sort_unstable_by_key(|r| r.start);
    ranges.dedup_by(|r, prev| {
        let adjacent_or_overlapping = prev.end >= r.start;
        if adjacent_or_overlapping {
            prev.end = prev.end.max(r.end);
        }
        adjacent_or_overlapping
    });
    ranges
}

fn complement(range: &Range) -> [Range; 2] {
    [i64::MIN..range.start, range.end..i64::MAX]
}

fn intersection(a: &Range, b: &Range) -> Range {
    a.start.max(b.start)..a.end.min(b.end)
}

fn step_back(ranges: Vec<Range>, inst: &Instruction) -> Vec<Range> {
    let skipped_ranges = ranges.iter().flat_map(|r| {
        complement(&inst.domain).map(|complement_subset| intersection(r, &complement_subset))
    });
    let mapped_ranges = ranges
        .iter()
        .map(|range| intersection(&inst.op.preimage(range), &inst.domain));
    merge_ranges(mapped_ranges.chain(skipped_ranges).collect())
}

fn main() {
    let instructions: Vec<Instruction> = TEXT.lines().map(|ln| ln.parse().unwrap()).collect();
    let part1 = instructions.iter().fold(2026, |acc, inst| inst.step(acc));
    println!("Part 1: {part1}");

    let part2: i64 = instructions
        .iter()
        .rev()
        .fold(vec![2026..2027], step_back)
        .iter()
        .map(|r| r.end - r.start)
        .sum();
    println!("Part 2: {part2}");
}

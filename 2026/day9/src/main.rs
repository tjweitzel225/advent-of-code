const TEXT: &str = include_str!("./input.txt");
type Grid = Vec<Vec<u8>>;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Dir {
    Left,
    Right,
    Up,
    Down,
}
use Dir::*;

const BASE_COSTS: [(u8, u64); 6] = [
    (b'|', 2),
    (b'-', 3),
    (b'F', 5),
    (b'7', 7),
    (b'L', 11),
    (b'J', 13),
];

const TRACES: [(u8, [Dir; 2]); 6] = [
    (b'|', [Up, Down]),
    (b'-', [Left, Right]),
    (b'L', [Up, Right]),
    (b'J', [Up, Left]),
    (b'7', [Down, Left]),
    (b'F', [Down, Right]),
];

impl Dir {
    const ALL: [Self; 4] = [Left, Right, Up, Down];
    fn opposite(self) -> Self {
        match self {
            Left => Right,
            Right => Left,
            Up => Down,
            Down => Up,
        }
    }
    fn step(self, (x, y): (usize, usize)) -> Option<(usize, usize)> {
        match self {
            Up => Some((x, y.checked_sub(1)?)),
            Down => Some((x, y + 1)),
            Left => Some((x.checked_sub(1)?, y)),
            Right => Some((x + 1, y)),
        }
    }
    fn connects_to(&self, tile: u8) -> bool {
        TRACES
            .iter()
            .any(|&(t, ds)| t == tile && ds.contains(&self.opposite()))
    }
}
fn tile_dirs(tile: u8) -> Option<[Dir; 2]> {
    TRACES.iter().find(|&&(t, _)| t == tile).map(|&(_, ds)| ds)
}

/// Length of the loop through `start` if it held `tile`; None if the path is open.
fn loop_len(grid: &Grid, start: (usize, usize), tile: u8) -> Option<u64> {
    let at = |p: (usize, usize)| {
        if p == start {
            Some(tile)
        } else {
            grid.get(p.1)?.get(p.0).copied()
        }
    };
    let mut heading = tile_dirs(tile)?[0];
    let (mut pos, mut len) = (start, 0);
    loop {
        pos = heading.step(pos)?;
        len += 1;
        if pos == start {
            return Some(len);
        }
        let ds = tile_dirs(at(pos)?)?;
        heading = if ds[0] == heading.opposite() {
            ds[1]
        } else {
            ds[0]
        };
    }
}

/// If there's only a single valid placement, return it.
/// Returns None for already placed, invalid p, or ambiguous.
fn valid_placements(grid: &Grid, p: (usize, usize), total: u64) -> Option<Vec<u8>> {
    if *grid.get(p.1)?.get(p.0)? != b'.' {
        return None;
    }
    let consistent = |ds: &[Dir; 2]| {
        Dir::ALL.iter().all(|&d| {
            let opens_d = ds.contains(&d);
            match d.step(p).and_then(|(x, y)| grid.get(y)?.get(x).copied()) {
                None | Some(b'#') => !opens_d, // boundary: closed
                Some(b'.') => true,            // unknown: no constraint
                Some(trace) => d.connects_to(trace) == opens_d,
            }
        })
    };

    // Get valid placements. If there are more than one, we exit with None.
    Some(
        TRACES
            .iter()
            .filter(|(tile, ds)| {
                consistent(ds) && loop_len(grid, p, *tile).is_none_or(|len| len == total)
            })
            .map(|&(tile, _)| tile)
            .collect(),
    )
}

fn place_ensured_tiles(grid: &mut Grid) -> u64 {
    let mut placed = 0;
    for y in 0..grid.len() {
        for x in 0..grid[y].len() {
            if let Some(tile) = valid_placements(grid, (x, y), placed)
                && tile.len() == 1
            {
                grid[y][x] = tile[0];
                placed += 1;
            }
        }
    }
    placed
}

// At each point --
// For each valid placement, write down your choice.
// Pass the next point to check to the function and recurse.
fn place_ambiguous_with_backtracking(grid: &mut Grid) -> u64 {
    fn place(grid: &mut Grid, points: &mut Vec<(usize, usize)>, total: u64) -> bool {
        match points.pop() {
            Some((x, y)) => {
                for c in valid_placements(grid, (x, y), total).unwrap_or_default() {
                    grid[y][x] = c;
                    if place(grid, points, total) {
                        return true;
                    }
                }
                grid[y][x] = b'.';
                points.push((x, y));
                false
            }
            None => true,
        }
    }

    let mut points_to_assign: Vec<_> = (0..grid.len())
        .flat_map(|y| (0..grid[y].len()).map(move |x| (x, y)))
        .filter(|&(x, y)| grid[y][x] == b'.')
        .rev()
        .collect();
    let count_unplaced = |g: &Grid| {
        g.iter()
            .flat_map(|row| row.iter())
            .filter(|&&c| c == b'.')
            .count() as u64
    };
    let total = grid.iter().flatten().filter(|&&c| c != b'#').count() as u64;
    let before = count_unplaced(grid);
    place(grid, &mut points_to_assign, total);
    before - count_unplaced(grid)
}

fn place(grid: &mut Grid, mut placer: impl FnMut(&mut Grid) -> u64) {
    while placer(grid) != 0 {}
}

fn price(grid: &Grid) -> u64 {
    let mut total = 0;
    for y in 0..grid.len() {
        for x in 0..grid[y].len() {
            if let Some(cost) = BASE_COSTS
                .iter()
                .find_map(|&(trace, cost)| (grid[y][x] == trace).then_some(cost))
            {
                let factor = 1 + y as u64 + 1000 * x as u64;
                total += cost * factor;
            }
        }
    }
    total
}

fn main() {
    let mut grid: Vec<Vec<u8>> = TEXT.lines().map(|row| row.as_bytes().to_vec()).collect();
    place(&mut grid, place_ensured_tiles);
    let part1 = price(&grid);
    println!("Part 1: {part1} microseconds");

    place(&mut grid, place_ambiguous_with_backtracking);
    let part2 = price(&grid);
    println!("Part 2: {part2} microseconds");
    for y in 0..grid.len() {
        for x in 0..grid[y].len() {
            print!("{}", grid[y][x] as char);
        }
        println!();
    }
}

// Getting myself used to compile-time const
const TEXT: &[u8] = include_str!("./input.txt").as_bytes();
const WIDTH: usize = {
    let mut i = 1;
    while TEXT[i] != b'\n' {
        i += 1
    }
    i
};
const STRIDE: usize = WIDTH + 1;
const HEIGHT: usize = TEXT.len() / STRIDE;
const INPUT: &[[u8; STRIDE]] = TEXT.as_chunks::<STRIDE>().0;

fn neighbor_idxs((x, y): (usize, usize)) -> impl Iterator<Item = (usize, usize)> {
    #[rustfmt::skip]
    const NEIGHBORS: [(isize, isize); 8] = [
        (-1, 1),  (0,  1),  (1, 1),
        (-1, 0),            (1, 0),
        (-1, -1), (0, -1),  (1, -1),
    ];
    NEIGHBORS.iter().filter_map(move |&(dx, dy)| {
        let nx = x.checked_add_signed(dx)?;
        let ny = y.checked_add_signed(dy)?;
        (nx < WIDTH && ny < HEIGHT).then_some((nx, ny))
    })
}

fn count_neighbors(grid: &[[u8; STRIDE]], x: usize, y: usize) -> Option<u8> {
    (grid.get(y)?.get(x)? == &b'@').then(|| {
        neighbor_idxs((x, y))
            .filter(|&(x, y)| grid[y][x] == b'@')
            .count() as u8
    })
}

fn is_accessible(grid: &[[u8; STRIDE]], x: usize, y: usize) -> bool {
    count_neighbors(grid, x, y).is_some_and(|n| n < 4)
}

fn main() {
    let all_coords = (0..HEIGHT).flat_map(|y| (0..STRIDE).map(move |x| (x, y)));
    let mut grid = INPUT.to_vec();
    let mut free_coords: Vec<_> = all_coords
        .filter(|&(x, y)| is_accessible(INPUT, x, y))
        .collect();
    println!("Part 1: {} Rolls", free_coords.len());

    for &(x, y) in &free_coords {
        grid[y][x] = b'x';
    }
    let mut removed = 0;
    while let Some(p) = free_coords.pop() {
        removed += 1;
        for (x, y) in neighbor_idxs(p) {
            if is_accessible(&grid, x, y) {
                grid[y][x] = b'x';
                free_coords.push((x, y));
            }
        }
    }
    println!("Part 2: {removed}");
}

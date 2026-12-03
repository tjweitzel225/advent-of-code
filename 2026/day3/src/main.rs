const TEXT: &str = include_str!("./input.txt").trim_ascii_end();

fn num_squares(grid: &[&[u8]]) -> u32 {
    let (length, width) = (grid.len(), grid[0].len());
    let coords = (0..length).flat_map(|y| (0..width).map(move |x| (x, y)));
    (1..width).fold(0, |squares, s| {
        squares
            + coords
                .clone()
                .filter(|&pos| forms_square_of_side_s(&grid, pos, s))
                .count() as u32
    })
}

fn forms_square_of_side_s(grid: &[&[u8]], pos: (usize, usize), s: usize) -> bool {
    let (x, y) = pos;
    let corners = [(x, y), (x + s, y), (x + s, y + s), (x, y + s)];
    corners.iter().all(|corner| {
        grid.get(corner.1)
            .and_then(|row| row.get(corner.0))
            .is_some_and(|&c| c == b'#')
    })
}

fn main() {
    let grid: Vec<_> = TEXT.lines().map(str::as_bytes).collect();
    let n = num_squares(&grid);
    println!("Part 1 | {n} squares")
}

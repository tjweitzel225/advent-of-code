const TEXT: &str = include_str!("./input.txt").trim_ascii_end();

fn is_hash(grid: &[&[u8]], (x, y): (usize, usize)) -> bool {
    grid.get(y)
        .and_then(|row| row.get(x))
        .is_some_and(|&c| c == b'#')
}

// --- Part 1 ---
fn num_squares(grid: &[&[u8]]) -> u32 {
    let (length, width) = (grid.len(), grid[0].len());
    let coords = (0..length).flat_map(|y| (0..width).map(move |x| (x, y)));
    let hash_coords: Vec<_> = coords.filter(|&p| is_hash(grid, p)).collect();
    (1..width).fold(0, |squares, s| {
        squares
            + hash_coords
                .iter()
                .filter(|&&pos| forms_square_of_side_s(grid, pos, s))
                .count() as u32
    })
}

fn forms_square_of_side_s(grid: &[&[u8]], (x, y): (usize, usize), s: usize) -> bool {
    let other_corners = [(x + s, y), (x + s, y + s), (x, y + s)];
    other_corners.iter().all(|&corner| is_hash(grid, corner))
}

// --- Part 2 ---
fn num_rotated_squares(grid: &[&[u8]]) -> u32 {
    let (length, width) = (grid.len(), grid[0].len());
    let coords = (0..length).flat_map(|y| (0..width).map(move |x| (x, y)));
    let hash_coords: Vec<_> = coords.filter(|&p| is_hash(grid, p)).collect();
    let candidate_corner_vectors = (1..width).flat_map(|s| (1..=s).map(move |a| (a, s - a)));
    candidate_corner_vectors.fold(0, |squares, c| {
        squares
            + hash_coords
                .iter()
                .filter(|&&pos| forms_diamond(&grid, pos, c).is_some())
                .count() as u32
    })
}

fn forms_diamond(
    grid: &[&[u8]],
    (x, y): (usize, usize),
    (dx, dy): (usize, usize), // vector to the clockwise corner
) -> Option<()> {
    let other_corners = [
        (x + dx, y + dy),
        ((x + dx).checked_sub(dy)?, y + dy + dx),
        (x.checked_sub(dy)?, y + dx),
    ];
    other_corners
        .iter()
        .all(|&corner| is_hash(&grid, corner))
        .then_some(())
}

fn main() {
    let grid: Vec<_> = TEXT.lines().map(str::as_bytes).collect();
    let n = num_squares(&grid);
    println!("Part 1 | {n} squares");

    let n = num_rotated_squares(&grid);
    println!("Part 2 | {n} squares");
}

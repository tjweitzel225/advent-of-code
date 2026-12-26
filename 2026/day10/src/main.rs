use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
    rc::Rc,
};

const TEXT: &str = include_str!("./input.txt").trim_ascii_end();

type Grid = Vec<Vec<Tile>>;
type Coord = (usize, usize);
type Distance = usize;

enum Tile {
    Crystal,
    Path,
    Robot,
    Shelter,
}

#[derive(Clone, Copy)]
enum Dir {
    L,
    R,
    U,
    D,
}

impl Dir {
    const ALL: [Self; 4] = [Self::L, Self::R, Self::U, Self::D];
    fn step(self, (x, y): Coord, grid: &Grid) -> Option<Coord> {
        match self {
            Self::U => Some((x, y.checked_sub(1)?)),
            Self::D => Some((x, y + 1)),
            Self::L => Some((x.checked_sub(1)?, y)),
            Self::R => Some((x + 1, y)),
        }
        .filter(|&(nx, ny)| {
            ny < grid.len() && nx < grid[0].len() && !matches!(grid[ny][nx], Tile::Crystal)
        })
    }
    fn broadcast(self, robots: &[Coord], grid: &Grid) -> Vec<Coord> {
        robots
            .iter()
            .map(|&r| self.step(r, grid).unwrap_or(r))
            .collect()
    }
}

fn parse_grid(text: &str) -> (Grid, Vec<Coord>) {
    let mut robots = Vec::new();
    let grid = text
        .lines()
        .enumerate()
        .map(|(y, ln)| {
            ln.chars()
                .enumerate()
                .map(|(x, c)| match c {
                    '#' => Tile::Crystal,
                    '.' => Tile::Path,
                    '@' => {
                        robots.push((x, y));
                        Tile::Robot
                    }
                    'S' => Tile::Shelter,
                    _ => unreachable!("unknown char"),
                })
                .collect()
        })
        .collect();
    (grid, robots)
}

fn grid_bfs(grid: &Grid, start: Coord) -> impl Iterator<Item = (Coord, Distance)> {
    let mut queue = VecDeque::from([(start, 0)]);
    let mut visited = HashSet::from([start]);
    std::iter::from_fn(move || {
        let (current, dist) = queue.pop_front()?;
        for (nx, ny) in Dir::ALL.iter().filter_map(|d| {
            d.step(current, grid)
                .filter(|&(nx, ny)| visited.insert((nx, ny)))
        }) {
            queue.push_back(((nx, ny), dist + 1));
        }
        Some((current, dist))
    })
}

fn a_star(grid: &Grid, initial_coords: &[Coord], shelter_coords: &[Coord]) -> Option<Distance> {
    type Coords = Rc<Vec<Coord>>;
    let initial_coords = Rc::new(initial_coords.to_vec());

    let mut cost_so_far: HashMap<Coords, Distance> = HashMap::new();
    cost_so_far.insert(initial_coords.clone(), 0);

    // BFS to map distances to shelter.
    // This is used as the heuristic for the A* algorithm.
    let distance_map = shelter_coords
        .iter()
        .flat_map(|&shelter| grid_bfs(grid, shelter))
        .fold(
            vec![vec![None; grid[0].len()]; grid.len()],
            |mut map, ((x, y), dist)| {
                map[y][x] = Some(dist);
                map
            },
        );

    let mut frontier = BinaryHeap::from([(Reverse(0), initial_coords)]);
    while let Some((_, robots)) = frontier.pop() {
        if *robots == shelter_coords {
            return Some(cost_so_far[&robots]);
        }
        for d in Dir::ALL {
            let new_coords = Rc::new(d.broadcast(&robots, grid));
            let new_cost = cost_so_far[&robots] + 1;
            if !cost_so_far.contains_key(&new_coords) || new_cost < cost_so_far[&new_coords] {
                cost_so_far.insert(new_coords.clone(), new_cost);
                let priority = new_cost
                    + new_coords
                        .iter()
                        .map(|&(x, y)| {
                            distance_map[y][x].expect("Robots land on distance-mapped tiles")
                        })
                        .max()
                        .expect("At least one robot.");
                frontier.push((Reverse(priority), new_coords.clone()));
            }
        }
    }
    None
}

fn main() {
    let puzzles = TEXT.split("\n\n").map(str::trim);
    let grids_and_robot_coords: Vec<_> = puzzles.map(parse_grid).collect();
    let bfs_solutions: Vec<Vec<(Coord, Distance)>> = grids_and_robot_coords
        .iter()
        .map(|(grid, robot_coords)| {
            let seek_shelter = |start: Coord| {
                grid_bfs(&grid, start).find_map(|((x, y), distance)| {
                    matches!(grid[y][x], Tile::Shelter).then(|| ((x, y), distance))
                })
            };
            robot_coords
                .iter()
                .map(|&start| seek_shelter(start).expect("Valid solution for each robot."))
                .collect()
        })
        .collect();
    let part1 = bfs_solutions
        .iter()
        .map(|puzzle_sols| puzzle_sols.iter().map(|(_, dist)| dist).sum::<Distance>())
        .product::<Distance>();
    println!("Part 1: {part1}");

    let part2: Distance = grids_and_robot_coords
        .iter()
        .map(|(grid, robot_coords)| {
            let shelter_coords: Vec<_> = (0..grid.len())
                .flat_map(|y| (0..grid[0].len()).map(move |x| (x, y)))
                .filter(|&(x, y)| matches!(grid[y][x], Tile::Shelter))
                .collect();
            a_star(grid, robot_coords, &shelter_coords).unwrap()
        })
        .product();
    println!("Part 2: {part2}")
}

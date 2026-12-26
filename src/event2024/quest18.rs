use std::collections::VecDeque;
use std::iter::from_fn;

use crate::util::grid::*;
use crate::util::point::*;

pub fn part1(notes: &str) -> u32 {
    let grid = Grid::parse(notes);
    irrigate(&grid, &[Point::new(0, 1)])
}

pub fn part2(notes: &str) -> u32 {
    let grid = Grid::parse(notes);
    irrigate(&grid, &[Point::new(0, 1), Point::new(grid.width - 1, grid.height - 2)])
}

pub fn part3(notes: &str) -> u32 {
    let grid = Grid::parse(notes);
    let mut distance = grid.same_size_with(0);

    for palm in grid.points().filter(|&point| grid[point] == b'P') {
        bfs(&grid, &[palm]).for_each(|(point, cost)| distance[point] += cost);
    }

    grid.points().filter(|&point| grid[point] == b'.').map(|point| distance[point]).min().unwrap()
}

fn irrigate(grid: &Grid<u8>, starts: &[Point]) -> u32 {
    bfs(grid, starts).filter(|&(point, _)| grid[point] == b'P').map(|(_, cost)| cost).max().unwrap()
}

fn bfs(grid: &Grid<u8>, starts: &[Point]) -> impl Iterator<Item = (Point, u32)> {
    let mut todo: VecDeque<_> = starts.iter().map(|&start| (start, 0)).collect();
    let mut seen = grid.same_size_with(false);

    starts.iter().for_each(|&start| seen[start] = true);

    from_fn(move || {
        let (point, cost) = todo.pop_front()?;

        for next in ORTHOGONAL.map(|o| point + o) {
            if grid.contains(next) && grid[next] != b'#' && !seen[next] {
                todo.push_back((next, cost + 1));
                seen[next] = true;
            }
        }

        Some((point, cost))
    })
}

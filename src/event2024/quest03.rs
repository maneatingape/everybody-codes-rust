use std::collections::VecDeque;

use crate::util::grid::*;
use crate::util::point::*;

pub fn part1(notes: &str) -> u32 {
    dig(notes, &ORTHOGONAL)
}

pub fn part2(notes: &str) -> u32 {
    dig(notes, &ORTHOGONAL)
}

pub fn part3(notes: &str) -> u32 {
    dig(notes, &DIAGONAL)
}

fn dig(notes: &str, neighbors: &[Point]) -> u32 {
    let grid = Grid::parse(notes);
    let mut depth = grid.same_size_with(0);
    let mut todo: VecDeque<_> = grid.points().filter(|&point| grid[point] == b'#').collect();

    while let Some(point) = todo.pop_front() {
        if neighbors
            .iter()
            .all(|&n| depth[point] <= if depth.contains(point + n) { depth[point + n] } else { 0 })
        {
            depth[point] += 1;
            todo.push_back(point);
        }
    }

    depth.bytes.iter().sum()
}

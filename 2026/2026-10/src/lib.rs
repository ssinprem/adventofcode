use std::collections::{BinaryHeap, HashMap};

use grid::Grid;

pub fn parse(file: String) -> Vec<(Grid<bool>, Vec<(usize,usize)>, Vec<(usize,usize)>)>
{
    file.split("\n\n").map(|region| {
        let mut robots = vec![];
        let mut shelters = vec![];
        let mut grid = Grid::new(0,0);
        for (row,line) in region.lines().enumerate() {
            grid.push_row(line.chars().enumerate().map(|(col,c)| {
                match c {
                    '#' => false,
                    '.' => true,
                    '@' => {
                        robots.push((row,col));
                        true
                    },
                    'S' => {
                        shelters.push((row,col));
                        true
                    }
                    _ => unreachable!()
                }
            }).collect());
        }
        (grid, robots, shelters)
    }).collect()
}

pub fn find_few_step(grid: &Grid<bool>, start: &(usize,usize), end: &(usize,usize)) -> usize {
    let mut stack = BinaryHeap::new();
    let mut best = HashMap::new();

    stack.push((0, *start));
    while let Some((step, curr)) = stack.pop() {
        if curr == *end {
            return step
        }

        if let Some(few_step) = best.get(&curr) {
            if step < *few_step {
                best.insert(curr, step);
            } else {
                continue;
            }
        } else {
            best.insert(curr, step);
        }


        for (dy,dx) in [(-1,0),(1,0),(0,1),(0,-1)] {
            if let Some(y) = curr.0.checked_add_signed(dy)
            && let Some(x) = curr.1.checked_add_signed(dx)
            && let Some(path) = grid.get(y, x)
            && *path
            {
                stack.push((step+1, (y,x)));
            }
        }
    }
    return 0;
}

pub mod part1 {
    use crate::{find_few_step, parse};
    pub fn solve(file: String) -> usize {
        let regions = parse(file);

        regions.iter().map(|(grid, robots, shelters)| {
            robots.iter().zip(shelters)
                .map(|(start, end)| {
                find_few_step(grid, start, end)
            }).sum::<usize>()
        }).product::<usize>()
    }
}

pub mod part2 {
    pub fn solve(_file: String) -> usize {
        0
    }
}

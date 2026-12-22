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

pub fn _display(grid: &Grid<bool>, robots: &[(usize, usize)], shelters: &[(usize, usize)]) {
    let rows = grid.rows();
    let cols = grid.cols();

    for row in 0..rows {
        for col in 0..cols {
            if robots.contains(&(row, col)) && shelters.contains(&(row, col)) {
                print!("E")
            } else if robots.contains(&(row, col)) {
                print!("@")
            } else if shelters.contains(&(row, col)){
                print!("S")
            } else if let Some(cell) = grid.get(row,col)
            && *cell
            {
                print!(" ")
            } else {
                print!("#")
            }
        }
        println!()
    }
}

pub mod part1 {
    use grid::Grid;
    use std::collections::{BinaryHeap, HashMap};
    use crate::parse;

    pub fn find_few_step(grid: &Grid<bool>, start: &(usize,usize), end: &(usize,usize)) -> usize {
        let mut stack = BinaryHeap::new();
        let mut best = HashMap::new();
    
        stack.push((0, *start));
        while let Some((step, curr)) = stack.pop() {
            if curr == *end {
                return step
            }
            if let Some(few_step) = best.get(&curr)
            && *few_step < step {
                continue;
            }
            best.insert(curr, step);
             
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
        0
    }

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
    use std::{cmp::Reverse, collections::{BinaryHeap, HashSet}};

    use grid::Grid;
    use crate::{_display, parse};

    pub fn find_few_step(grid: &Grid<bool>, robots: &[(usize,usize)], shelters: &[(usize,usize)]) -> usize {
        let mut stack = BinaryHeap::new();
        let mut seen = HashSet::new();
        let robots = robots.into_iter().copied().collect::<Vec<_>>();
        let shelters = shelters.into_iter().copied().collect::<Vec<_>>();
        stack.push((Reverse(0), 0,  robots.clone()));
        seen.insert(robots.clone());
        while let Some((Reverse(step),_,   curr_robots)) = stack.pop() {
            if curr_robots.clone() == shelters {
                return step;
            }
            for (dy,dx) in [(-1,0),(1,0),(0,1),(0,-1)] {
                let next_robots: Vec<(usize, usize)> = curr_robots.iter().map(|(y,x)| {
                    if let Some(ny) = y.checked_add_signed(dy)
                    && let Some(nx) = x.checked_add_signed(dx)
                    && let Some(next_cell) = grid.get(ny, nx)
                    && *next_cell
                    {
                        (ny,nx)
                    } else {
                        (*y,*x)
                    }
                }).collect();

                if seen.insert(next_robots.clone()) {
                    // println!("{step}");
                    // _display(grid, &curr_robots, &shelters);
                    // utility::_pause();
                    stack.push((
                        Reverse(step+1),
                        next_robots.iter().zip(robots.clone()).map(|(curr, origin)| {
                            origin.0.abs_diff(curr.0) + origin.1.abs_diff(curr.1)
                        }).sum(),
                        next_robots
                    ));
                }
            }
        }
        0
    }

    pub fn solve(file: String) -> usize {
        let regions = parse(file);
        regions.iter().map(|(grid, robots, shelters)| {
            find_few_step(grid, robots, shelters)
        }).inspect(|n| println!("={n}")).product::<usize>()
    }
}

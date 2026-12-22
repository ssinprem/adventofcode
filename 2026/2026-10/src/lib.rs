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
    use std::{cmp::Reverse, collections::{BinaryHeap, HashMap, HashSet, VecDeque}};

    use grid::Grid;
    use crate::{_display, parse};

    // BFS distance from `src` to every cell (u16::MAX = unreachable)
    fn dist_map(grid: &Grid<bool>, src: (usize, usize)) -> Grid<u16> {
        let mut dist = Grid::init(grid.rows(), grid.cols(), u16::MAX);
        let mut queue = VecDeque::new();
        dist[src] = 0;
        queue.push_back(src);
        while let Some((y, x)) = queue.pop_front() {
            for (dy, dx) in [(-1, 0), (1, 0), (0, 1), (0, -1)] {
                if let Some(ny) = y.checked_add_signed(dy)
                    && let Some(nx) = x.checked_add_signed(dx)
                    && let Some(&open) = grid.get(ny, nx)
                    && open
                    && dist[(ny, nx)] == u16::MAX
                {
                    dist[(ny, nx)] = dist[(y, x)] + 1;
                    queue.push_back((ny, nx));
                }
            }
        }
        dist
    }

    pub fn find_few_step(grid: &Grid<bool>, robots: &[(usize, usize)], shelters: &[(usize, usize)]) -> usize {
        let dists: Vec<Grid<u16>> = shelters.iter().map(|&s| dist_map(grid, s)).collect();
        // admissible heuristic: the farthest robot needs at least this many moves
        let h = |st: &[(usize, usize)]| -> usize {
            st.iter().zip(&dists).map(|(&p, d)| d[p] as usize).max().unwrap()
        };

        let start = robots.to_vec();
        let goal = shelters.to_vec();
        let mut best: HashMap<Vec<(usize, usize)>, usize> = HashMap::new();
        let mut heap = BinaryHeap::new();
        best.insert(start.clone(), 0);
        heap.push(Reverse((h(&start), 0usize, start)));

        while let Some(Reverse((_, step, cur))) = heap.pop() {
            if cur == goal {
                return step;
            }
            if best[&cur] < step {
                continue;
            }
            for (dy, dx) in [(-1, 0), (1, 0), (0, 1), (0, -1)] {
                let next: Vec<(usize, usize)> = cur.iter().map(|&(y, x)| {
                    if let Some(ny) = y.checked_add_signed(dy)
                        && let Some(nx) = x.checked_add_signed(dx)
                        && let Some(&open) = grid.get(ny, nx)
                        && open
                    {
                        (ny, nx)
                    } else {
                        (y, x)
                    }
                }).collect();
                let next_step = step + 1;
                if best.get(&next).is_none_or(|&b| next_step < b) {
                    best.insert(next.clone(), next_step);
                    heap.push(Reverse((next_step + h(&next), next_step, next)));
                }
            }
        }
        0
    }

    pub fn solve(file: String) -> usize {
        let regions = parse(file);
        regions.iter().map(|(grid, robots, shelters)| {
            find_few_step(grid, robots, shelters)
        }).product::<usize>()
    }
}

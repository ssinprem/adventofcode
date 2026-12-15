use std::collections::HashSet;

use grid::Grid;

#[derive(Debug, PartialEq, Eq, Clone, Copy, PartialOrd, Ord, Hash)]
pub enum Axis {
    N,
    E,
    W,
    S,
}

#[derive(Debug, Default, PartialEq, Eq, Clone, Copy, PartialOrd, Ord, Hash)]
pub enum Cell {
    #[default]
    Obstruct,
    Damaged([bool; 4]),
    Trace(Axis, Axis),
}

pub fn opposite(dir: &Axis) -> Axis {
    match dir {
        Axis::N => Axis::S,
        Axis::S => Axis::N,
        Axis::E => Axis::W,
        Axis::W => Axis::E,
    }
}

pub fn get_print_time(trace: &Cell) -> u64 {
    match trace {
        Cell::Trace(Axis::N, Axis::S) => 2,  // |
        Cell::Trace(Axis::E, Axis::W) => 3,  // -
        Cell::Trace(Axis::E, Axis::S) => 5,  // F
        Cell::Trace(Axis::W, Axis::S) => 7,  // 7
        Cell::Trace(Axis::N, Axis::E) => 11, // L
        Cell::Trace(Axis::N, Axis::W) => 13, // J
        _ => 0,
    }
}

pub fn cal_print_time(grid: &Grid<Cell>) -> u64 {
    let rows = grid.rows();
    let cols = grid.cols();

    (0..rows)
        .map(|row| {
            (0..cols)
                .map(|col| {
                    let factor = (1 + row + 1000 * col) as u64;
                    factor * get_print_time(grid.get(row, col).unwrap())
                })
                .sum::<u64>()
        })
        .sum::<u64>()
}

pub fn _display(grid: &Grid<Cell>) {
    let rows = grid.rows();
    let cols = grid.cols();
    println!("{}", "=".repeat(cols));
    for row in 0..rows {
        for col in 0..cols {
            print!(
                "{}",
                match grid.get(row, col) {
                    Some(Cell::Damaged([false, false, false, false])) => " ",
                    Some(Cell::Damaged([true, true, true, true])) => "╬",
                    Some(Cell::Damaged([true, true, true, false])) => "╩",
                    Some(Cell::Damaged([true, true, false, true])) => "╠",
                    Some(Cell::Damaged([true, false, true, true])) => "╣",
                    Some(Cell::Damaged([false, true, true, true])) => "╦",
                    Some(Cell::Obstruct) => "#",
                    Some(Cell::Trace(Axis::N, Axis::S)) => "┃",
                    Some(Cell::Trace(Axis::E, Axis::W)) => "━",
                    Some(Cell::Trace(Axis::E, Axis::S)) => "┏",
                    Some(Cell::Trace(Axis::W, Axis::S)) => "┓",
                    Some(Cell::Trace(Axis::N, Axis::E)) => "┗",
                    Some(Cell::Trace(Axis::N, Axis::W)) => "┛",
                    Some(_) => "?",
                    None => " ",
                }
            )
        }
        println!()
    }
}

pub fn parse(file: &str) -> Grid<Cell> {
    let mut grid = Grid::new(0, 0);
    file.lines().for_each(|line| {
        grid.push_row(
            line.chars()
                .map(|c| match c {
                    '.' => Cell::Damaged([true; 4]),
                    '#' => Cell::Obstruct,
                    'F' => Cell::Trace(Axis::E, Axis::S),
                    '-' => Cell::Trace(Axis::E, Axis::W),
                    '7' => Cell::Trace(Axis::W, Axis::S),
                    '|' => Cell::Trace(Axis::N, Axis::S),
                    'J' => Cell::Trace(Axis::N, Axis::W),
                    'L' => Cell::Trace(Axis::N, Axis::E),
                    _ => unreachable!(),
                })
                .collect(),
        );
    });

    grid
}

pub fn fix_board(grid: &mut Grid<Cell>) {
    let rows = grid.rows();
    let cols = grid.cols();

    for row in 0..rows {
        for col in 0..cols {
            if !matches!(grid.get(row, col), Some(Cell::Damaged(_))) {
                continue;
            }
            let mut avaiable = vec![];
            let mut touch: Vec<_> = vec![];
            let nearby_cell = [Axis::N, Axis::E, Axis::W, Axis::S].map(|dir| {
                let (dx, dy) = match dir {
                    Axis::N => (0, -1),
                    Axis::E => (1, 0),
                    Axis::W => (-1, 0),
                    Axis::S => (0, 1),
                };
                (
                    dir,
                    grid.get((row as isize + dy) as usize, (col as isize + dx) as usize),
                )
            });
            for (dir, nearby) in nearby_cell {
                if let Some(nearby) = nearby
                    && match nearby {
                        Cell::Damaged(_) => true,
                        Cell::Obstruct => false,
                        Cell::Trace(a, _) if dir == opposite(a) => true,
                        Cell::Trace(_, a) if dir == opposite(a) => true,
                        _ => false,
                    }
                {
                    avaiable.push(dir);
                }
                if let Some(nearby) = nearby
                    && match nearby {
                        Cell::Trace(a, _) if dir == opposite(a) => true,
                        Cell::Trace(_, a) if dir == opposite(a) => true,
                        Cell::Obstruct => false,
                        _ => false,
                    }
                {
                    touch.push(dir);
                }
            }
            if avaiable.len() == 2 {
                let curr = grid.get_mut(row, col).unwrap();
                *curr = Cell::Trace(avaiable[0], avaiable[1]);
                continue;
            }
            if touch.len() == 2 {
                let curr = grid.get_mut(row, col).unwrap();
                *curr = Cell::Trace(touch[0], touch[1]);
                continue;
            }

            if let Some(curr) = grid.get_mut(row, col)
                && let Cell::Damaged(ok) = *curr
            {
                ([Axis::N, Axis::E, Axis::W, Axis::S])
                    .iter()
                    .enumerate()
                    .for_each(|(i, dir)| {
                        if !avaiable.contains(dir) && !touch.contains(dir) {
                            let mut new_ok = ok;
                            new_ok[i] = false;
                            *curr = Cell::Damaged(new_ok);
                        }
                    });
            }
        }
    }
}

pub mod part1 {
    use crate::{cal_print_time, fix_board, parse};

    pub fn solve(file: String) -> u64 {
        let mut grid = parse(&file);
        loop {
            let before = grid.clone();
            fix_board(&mut grid);
            if before == grid {
                break;
            }
        }
        cal_print_time(&grid)
    }
}

pub fn loop_fix_board(grid: &mut Grid<Cell>) {
    loop {
        let before = grid.clone();
        fix_board(grid);
        if before == *grid {
            break;
        }
    }
}

const DIRS: [Axis; 4] = [Axis::N, Axis::E, Axis::W, Axis::S];

fn step(r: usize, c: usize, d: Axis) -> Option<(usize, usize)> {
    match d {
        Axis::N => r.checked_sub(1).map(|r| (r, c)),
        Axis::W => c.checked_sub(1).map(|c| (r, c)),
        Axis::E => Some((r, c + 1)),
        Axis::S => Some((r + 1, c)),
    }
}

/// Can the neighbour in direction `d` of (r,c) be connected to (r,c)?
fn can_link(grid: &Grid<Cell>, r: usize, c: usize, d: Axis) -> bool {
    let Some((nr, nc)) = step(r, c, d) else {
        return false;
    };
    match grid.get(nr, nc) {
        Some(Cell::Trace(a, b)) => *a == opposite(&d) || *b == opposite(&d),
        Some(Cell::Damaged(f)) => f[DIRS.iter().position(|x| *x == opposite(&d)).unwrap()],
        _ => false,
    }
}

fn is_touching(grid: &Grid<Cell>, r: usize, c: usize, d: Axis) -> bool {
    let Some((nr, nc)) = step(r, c, d) else {
        return false;
    };
    matches!(grid.get(nr, nc),
        Some(Cell::Trace(a, b)) if *a == opposite(&d) || *b == opposite(&d))
}

/// Err(()) on a dead end, Ok(changed) otherwise.
fn fix_cell(grid: &mut Grid<Cell>, r: usize, c: usize) -> Result<bool, ()> {
    let Some(&Cell::Damaged(old)) = grid.get(r, c) else {
        return Ok(false);
    };

    let mut flags = [false; 4];
    let mut touch = vec![];
    for (i, d) in DIRS.iter().enumerate() {
        flags[i] = old[i] && can_link(grid, r, c, *d);
        if is_touching(grid, r, c, *d) {
            touch.push(*d);
        }
    }
    let avail: Vec<Axis> = (0..4).filter(|&i| flags[i]).map(|i| DIRS[i]).collect();

    let new = if avail.len() < 2 || touch.len() > 2 {
        return Err(());
    } else if avail.len() == 2 {
        Cell::Trace(avail[0], avail[1])
    } else if touch.len() == 2 {
        Cell::Trace(touch[0], touch[1])
    } else {
        Cell::Damaged(flags)
    };
    let changed = new != Cell::Damaged(old);
    *grid.get_mut(r, c).unwrap() = new;
    Ok(changed)
}

/// Worklist propagation; seeds are the cells that just changed.
pub fn propagate(grid: &mut Grid<Cell>, seeds: Vec<(usize, usize)>) -> bool {
    let mut q = seeds;
    while let Some((r, c)) = q.pop() {
        for d in DIRS {
            let Some((nr, nc)) = step(r, c, d) else {
                continue;
            };
            match fix_cell(grid, nr, nc) {
                Err(()) => return false,
                Ok(true) => q.push((nr, nc)),
                Ok(false) => {}
            }
        }
    }
    true
}

/// Cheap whole-grid sanity check used to prune the search:
/// - every Trace end must meet a Trace pointing back, or a Damaged cell that allows it
/// - a closed cycle is only OK if it's the one and only loop and nothing is left damaged
fn viable(grid: &Grid<Cell>) -> bool {
    let rows = grid.rows();
    let cols = grid.cols();
    let idx = |r: usize, c: usize| r * cols + c;
    let mut parent: Vec<usize> = (0..rows * cols).collect();
    fn find(p: &mut Vec<usize>, mut x: usize) -> usize {
        while p[x] != x {
            p[x] = p[p[x]];
            x = p[x];
        }
        x
    }
    let mut cycle = false;
    let mut damaged = false;
    for r in 0..rows {
        for c in 0..cols {
            match grid.get(r, c) {
                Some(Cell::Damaged(_)) => damaged = true,
                Some(Cell::Trace(a, b)) => {
                    for d in [*a, *b] {
                        let Some((nr, nc)) = step(r, c, d) else {
                            return false;
                        };
                        match grid.get(nr, nc) {
                            Some(Cell::Trace(x, y)) => {
                                if *x != opposite(&d) && *y != opposite(&d) {
                                    return false;
                                }
                                if d == Axis::E || d == Axis::S {
                                    let (ra, rb) = (find(&mut parent, idx(r, c)), find(&mut parent, idx(nr, nc)));
                                    if ra == rb {
                                        cycle = true;
                                    } else {
                                        parent[ra] = rb;
                                    }
                                }
                            }
                            Some(Cell::Damaged(f)) => {
                                if !f[DIRS.iter().position(|x| *x == opposite(&d)).unwrap()] {
                                    return false;
                                }
                            }
                            _ => return false,
                        }
                    }
                }
                _ => {}
            }
        }
    }
    if !cycle {
        return true;
    }
    if damaged {
        return false;
    }
    let mut root = None;
    for r in 0..rows {
        for c in 0..cols {
            if matches!(grid.get(r, c), Some(Cell::Trace(..))) {
                let f = find(&mut parent, idx(r, c));
                if *root.get_or_insert(f) != f {
                    return false;
                }
            }
        }
    }
    true
}

/// Pick the Damaged cell to branch on: prefer ones touching a Trace, fewest options first.
fn pick_cell(grid: &Grid<Cell>) -> Option<(usize, usize)> {
    let mut best: Option<((usize, usize), (bool, usize))> = None;
    for r in 0..grid.rows() {
        for c in 0..grid.cols() {
            if let Some(Cell::Damaged(f)) = grid.get(r, c) {
                let touching = DIRS.iter().any(|d| is_touching(grid, r, c, *d));
                let key = (!touching, f.iter().filter(|x| **x).count());
                if best.as_ref().is_none_or(|(_, k)| key < *k) {
                    best = Some(((r, c), key));
                }
            }
        }
    }
    best.map(|(p, _)| p)
}

pub fn fix_all_board(grid: &mut Grid<Cell>) {
    let mut stack = vec![grid.clone()];

    while let Some(curr) = stack.pop() {
        let Some((r, c)) = pick_cell(&curr) else {
            if is_single_loop(&curr) {
                *grid = curr;
                return;
            }
            continue;
        };

        let Some(&Cell::Damaged(ok)) = curr.get(r, c) else {
            unreachable!()
        };
        for i in 0..4 {
            for j in (i + 1)..4 {
                if ok[i] && ok[j] {
                    let mut g = curr.clone();
                    *g.get_mut(r, c).unwrap() = Cell::Trace(DIRS[i], DIRS[j]);
                    if propagate(&mut g, vec![(r, c)]) && viable(&g) {
                        stack.push(g);
                    }
                }
            }
        }
    }
}

pub fn find_loop(grid: &Grid<Cell>) -> Result<Vec<Vec<(isize,isize)>>, String> {
    let rows = grid.rows();
    let cols = grid.cols();
    
    let mut history = HashSet::new();
    let mut paths = Vec::new();
    
    loop {
        let first = (0..rows)
            .find_map(|row| {
                (0..cols).find_map(|col| {
                    if matches!(grid.get(row, col), Some(&Cell::Trace(_, _)))
                    && ! history.contains(&(row as isize,col as isize))
                    {
                        return Some((row as isize, col as isize));
                    } else {
                        None
                    }
                })
            });
        if first.is_none() {
            break;
        }

        let mut last_dir = None;
        let mut curr = first.unwrap();
        let mut path = Vec::new();
        loop {
            // println!("| {curr:?} {:?}   |  last dir -> {:?}", grid.get(curr.0, curr.1), last_dir);
            if let Some(cell) = grid.get(curr.0, curr.1)
                && let Cell::Trace(a, b) = cell
            {
                history.insert(curr);
                path.push(curr);
                let dir = if last_dir.is_none() {
                    a
                } else if a == &opposite(last_dir.unwrap()) {
                    b
                } else if b == &opposite(last_dir.unwrap()) {
                    a
                } else {
                    return Err("next Trace no matched".to_string());
                };
    
                let next = match dir {
                    Axis::N => (curr.0 - 1, curr.1),
                    Axis::E => (curr.0, curr.1 + 1),
                    Axis::W => (curr.0, curr.1 - 1),
                    Axis::S => (curr.0 + 1, curr.1),
                };
    
                if let Some(next_cell) = grid.get(next.0, next.1) {
                    if let Cell::Trace(a, b) = next_cell {
                        if dir == &opposite(a) {
                            last_dir = Some(dir);
                        } else if dir == &opposite(b) {
                            last_dir = Some(dir);
                        } else {
                            return Err("next is block".to_string());
                        }
                    } else if next_cell == &Cell::Obstruct {
                        return Err("next is block".to_string());
                    } else if paths.is_empty() {
                        return Err("path in progress".to_string());
                    } else {
                        return Err("more than 1 loop".to_string());
                    }
                }
    
                curr = next;
                if curr == first.unwrap() {
                    paths.push(path);
                    break;
                }
            } else {
                return Err("next is block".to_string());
            }
        }
    }
    Ok(paths)
}

pub fn is_single_loop(grid: &Grid<Cell>) -> bool {
    if grid.iter().any(|c| matches!(c, Cell::Damaged(_))) {
        return false;
    }
    if let Ok(loops) = find_loop(grid)
        && loops.len() == 1
        && loops[0].len() == grid
            .iter()
            .filter(|c| matches!(c, Cell::Trace(_, _)))
            .count()
    {
        return true;
    }
    return false;
}
pub mod part2 {
    use crate::{_display, cal_print_time, fix_all_board, loop_fix_board, parse};

    pub fn solve(file: String) -> u64 {
        let mut grid = parse(&file);
        loop_fix_board(&mut grid);
        fix_all_board(&mut grid);
        _display(&grid);
        cal_print_time(&grid)
    }
}

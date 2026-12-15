use std::{cmp::Reverse, collections::HashSet};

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
    for row in 0..rows.min(20) {
        for col in 0..cols.min(20) {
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

pub fn fix_all_board(grid: &mut Grid<Cell>) {
    let rows = grid.rows();
    let cols = grid.cols();

    let mut stack = Vec::new();
    let mut history = HashSet::new();
    let remain_cell =
        |gs: &Grid<Cell>| gs.iter().filter(|g| matches!(g, &Cell::Damaged(_))).count();

    stack.push((remain_cell(&grid), grid.clone()));

    while let Some((_, curr_grid)) = stack.pop() {
        if !history.insert(curr_grid.clone()) {
            continue;
        }

        // println!("remain {remain}");
        match find_loop(&curr_grid) {
            Ok(loops) => {
                if loops.len() != 1 {
                    println!(" loop with {}", loops.len());
                    continue;
                }
                if loops.first().unwrap().len() != curr_grid
                    .iter()
                    .filter(|t| matches!(t, Cell::Trace(_, _)))
                    .count()
                {
                    println!(" 1 loop with {} cell", loops[0].len());
                    continue;
                } else {
                    *grid = curr_grid;
                    return;
                }
            },
            Err(e) if e == "path in progress" => {},
            _ => { continue; }
        };
        if let Some(first) = (0..rows).find_map(|row| {
            (0..cols).find_map(|col| {
                if matches!(curr_grid.get(row, col), Some(&Cell::Damaged(_))) {
                    return Some((row as isize, col as isize));
                } else {
                    None
                }
            })
        }) {
            let first_damage_cell = curr_grid.get(first.0, first.1).unwrap();
            for (matches, trace) in [
                (
                    matches!(first_damage_cell, Cell::Damaged([true, true, _, _])),
                    Cell::Trace(Axis::N, Axis::E),
                ),
                (
                    matches!(first_damage_cell, Cell::Damaged([true, _, true, _])),
                    Cell::Trace(Axis::N, Axis::W),
                ),
                (
                    matches!(first_damage_cell, Cell::Damaged([true, _, _, true])),
                    Cell::Trace(Axis::N, Axis::S),
                ),
                (
                    matches!(first_damage_cell, Cell::Damaged([_, true, true, _])),
                    Cell::Trace(Axis::E, Axis::W),
                ),
                (
                    matches!(first_damage_cell, Cell::Damaged([_, true, _, true])),
                    Cell::Trace(Axis::E, Axis::S),
                ),
                (
                    matches!(first_damage_cell, Cell::Damaged([_, _, true, true])),
                    Cell::Trace(Axis::W, Axis::S),
                ),
            ] {
                if matches {
                    let mut new_grid = curr_grid.clone();
                    let cell = new_grid.get_mut(first.0, first.1).unwrap();
                    *cell = trace;
                    loop_fix_board(&mut new_grid);
                    stack.push((remain_cell(&new_grid), new_grid));
                }
            }

            println!(" ==> {} / {}", stack.len(), history.len());
            stack.sort_by_key(|(r, _)| Reverse(*r));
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
                    } else {
                        return Err("path in progress".to_string());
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

use grid::Grid;

pub fn rating(board: &Grid<bool>) -> u64 {
    let rows = board.rows();
    let cols = board.cols();
    let mut id = 0;
    let mut rate = 0;
    for row in 0..rows {
        for col in 0..cols {
            if board.get(row, col) == Some(&true) {
                rate += 2_u32.pow(id) as u64;
            }
            id += 1;
        }
    }
    rate
}

pub fn parse(file: String) -> Grid<bool> {
    let mut board = grid::Grid::new(0, 0);
    file.lines().for_each(|line| {
        board.push_row(
            line.chars()
                .map(|char| match char {
                    '.' => false,
                    '#' => true,
                    _ => unreachable!(),
                })
                .collect(),
        );
    });
    board
}

pub fn _display(board: &Grid<bool>) {
    let rows = board.rows();
    let cols = board.cols();

    for row in 0..rows {
        for col in 0..cols {
            if Some(&true) == board.get(row, col) {
                print!("#");
            } else {
                print!(".");
            }
        }
        println!();
    }
}

pub fn process(board: &Grid<bool>) -> Grid<bool> {
    let rows = board.rows();
    let cols = board.cols();
    let mut new_board = board.clone();

    for row in 0..rows {
        for col in 0..cols {
            let cnt_adj_bug = [(-1, 0), (1, 0), (0, -1), (0, 1)]
                .iter()
                .filter(|(dx, dy)| {
                    let y = (row as isize + dy) as usize;
                    let x = (col as isize + dx) as usize;
                    Some(&true) == board.get(y, x)
                })
                .count();

            if let Some(is_bug) = new_board.get_mut(row, col) {
                if *is_bug {
                    if cnt_adj_bug != 1 {
                        *is_bug = false
                    }
                } else {
                    if [1, 2].contains(&cnt_adj_bug) {
                        *is_bug = true
                    }
                }
            }
        }
    }

    new_board
}

pub mod part1 {
    use std::collections::HashSet;

    use crate::{_display, parse, process, rating};

    pub fn solve(file: String) -> u64 {
        let mut history = HashSet::new();
        let mut board = parse(file);
        for _i in 0.. {
            board = process(&board);
            if !history.insert(board.clone()) {
                _display(&board);
                return rating(&board);
            }
        }
        0
    }
}

pub mod part2 {
    pub fn solve(_file: String) -> u64 {
        0
    }
}

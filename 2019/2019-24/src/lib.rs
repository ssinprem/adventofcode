use grid::Grid;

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

pub mod part1 {
    use crate::{_display, parse};
    use grid::Grid;
    use std::collections::HashSet;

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
    use crate::parse;
    use grid::Grid;
    use std::collections::VecDeque;

    fn process(floors: &VecDeque<Grid<bool>>) -> VecDeque<Grid<bool>> {
        let mut new_floors = floors.clone();

        let top_floor = floors.front().unwrap();
        let deep_floor = floors.back().unwrap();
        let rows = top_floor.rows();
        let cols = top_floor.cols();
        let center = (cols / 2, rows / 2);
        let mut new_top = Grid::new(rows, cols);
        let mut new_deep = Grid::new(rows, cols);
        new_top.fill(false);
        new_deep.fill(false);

        let transform = |is_bug: &mut bool, near_bug: usize| {
            if *is_bug {
                if near_bug != 1 {
                    *is_bug = false
                }
            } else {
                if [1, 2].contains(&near_bug) {
                    *is_bug = true
                }
            }
        };

        let check_above_floor = |row: usize, col: usize, above_floor: &Grid<bool>| -> usize {
            let mut cnt = 0;
            if row == 0 {
                // above_center
                let (x, y) = (center.0, center.1 - 1);
                if Some(&true) == above_floor.get(y, x) {
                    cnt += 1
                }
            }
            if row == rows - 1 {
                // below_center
                let (x, y) = (center.0, center.1 + 1);
                if Some(&true) == above_floor.get(y, x) {
                    cnt += 1
                }
            }
            if col == 0 {
                // left center
                let (x, y) = (center.0 - 1, center.1);
                if Some(&true) == above_floor.get(y, x) {
                    cnt += 1
                }
            }
            if col == cols - 1 {
                // right center
                let (x, y) = (center.0 + 1, center.1);
                if Some(&true) == above_floor.get(y, x) {
                    cnt += 1
                }
            }
            cnt
        };

        let check_below_floor = |row: usize, col: usize, below_floor: &Grid<bool>| -> usize {
            let mut cnt = 0;
            match (col, row) {
                /* above_center */
                (x, y) if (x, y) == (center.0, center.1 - 1) => {
                    (0..cols).for_each(|deep_x| {
                        if Some(&true) == below_floor.get(0, deep_x) {
                            cnt += 1
                        }
                    });
                }
                /* below_center */
                (x, y) if (x, y) == (center.0, center.1 + 1) => {
                    (0..cols).for_each(|deep_x| {
                        if Some(&true) == below_floor.get(rows - 1, deep_x) {
                            cnt += 1
                        }
                    });
                }
                /* left_center */
                (x, y) if (x, y) == (center.0 - 1, center.1) => {
                    (0..rows).for_each(|deep_y| {
                        if Some(&true) == below_floor.get(deep_y, 0) {
                            cnt += 1
                        }
                    });
                }
                /* right_center */
                (x, y) if (x, y) == (center.0 + 1, center.1) => {
                    (0..rows).for_each(|deep_y| {
                        if Some(&true) == below_floor.get(deep_y, cols - 1) {
                            cnt += 1
                        }
                    });
                }
                _ => {}
            }
            cnt
        };

        let dept = floors.len();
        for (f, floor) in new_floors.iter_mut().enumerate() {
            for row in 0..rows {
                for col in 0..cols {
                    if (col, row) == center {
                        continue;
                    }

                    let mut near_bug = 0;
                    [(-1, 0), (0, -1), (1, 0), (0, 1)]
                        .iter()
                        .for_each(|(dx, dy)| {
                            let y = (row as isize + dy) as usize;
                            let x = (col as isize + dx) as usize;
                            if Some(&true) == floors[f].get(y, x) {
                                near_bug += 1;
                            }
                        });

                    // outbound cell, observe bug from above floor
                    if f > 0 {
                        near_bug += check_above_floor(row, col, &floors[f - 1]);
                    }
                    // inside cell, observe bug from below floor
                    if f < dept - 1 {
                        near_bug += check_below_floor(row, col, &floors[f + 1]);
                    }

                    if let Some(is_bug) = floor.get_mut(row, col) {
                        transform(is_bug, near_bug);
                    }
                }
            }
        }

        for row in 0..rows {
            for col in 0..cols {
                // for new top floor observe from current top
                if let Some(is_bug) = new_top.get_mut(row, col) {
                    transform(is_bug, check_below_floor(row, col, top_floor));
                }
                // for new deep floor observe from current deep
                if let Some(is_bug) = new_deep.get_mut(row, col) {
                    transform(is_bug, check_above_floor(row, col, deep_floor));
                }
            }
        }
        if new_top.iter().filter(|c| **c).count() != 0 {
            new_floors.push_front(new_top);
        }
        if new_deep.iter().filter(|c| **c).count() != 0 {
            new_floors.push_back(new_deep);
        }
        new_floors
    }

    pub fn solve(file: String, round: usize) -> usize {
        let mut floors = VecDeque::new();
        let mut floor = parse(file);
        let center = floor.get_mut(2, 2).unwrap();
        *center = false;
        floors.push_back(floor);
        for _i in 0..round {
            floors = process(&floors);
        }

        floors
            .iter()
            .map(|grid| grid.iter().filter(|c| **c).count())
            .sum()
    }
}

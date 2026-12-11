use grid::Grid;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Axis {
    N,
    E,
    W,
    S,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub enum Cell {
    #[default]
    Damaged,
    Obstruct,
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
        Cell::Trace(Axis::N, Axis::S) => 2, // |
        Cell::Trace(Axis::S, Axis::N) => 2, // |

        Cell::Trace(Axis::W, Axis::E) => 3, // -
        Cell::Trace(Axis::E, Axis::W) => 3, // -

        Cell::Trace(Axis::S, Axis::E) => 5, // F
        Cell::Trace(Axis::E, Axis::S) => 5, // F

        Cell::Trace(Axis::W, Axis::S) => 7, // 7
        Cell::Trace(Axis::S, Axis::W) => 7, // 7

        Cell::Trace(Axis::N, Axis::E) => 11, // L
        Cell::Trace(Axis::E, Axis::N) => 11, // L

        Cell::Trace(Axis::W, Axis::N) => 13, // J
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
                    Some(Cell::Damaged) => ".",
                    Some(Cell::Obstruct) => "#",
                    Some(Cell::Trace(Axis::N, Axis::S)) => "|",
                    Some(Cell::Trace(Axis::E, Axis::W)) => "-",
                    Some(Cell::Trace(Axis::E, Axis::S)) => "F",
                    Some(Cell::Trace(Axis::W, Axis::S)) => "7",
                    Some(Cell::Trace(Axis::N, Axis::E)) => "L",
                    Some(Cell::Trace(Axis::N, Axis::W)) => "J",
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
                    '.' => Cell::Damaged,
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

    loop {
        let before = grid.iter().filter(|c| c != &&Cell::Damaged).count();

        for row in 0..rows {
            for col in 0..cols {
                if grid.get(row, col) != Some(&Cell::Damaged) {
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
                            Cell::Damaged => true,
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
            }
        }
        let after = grid.iter().filter(|c| c != &&Cell::Damaged).count();
        if before == after {
            break;
        }
    }
}

pub mod part1 {
    use crate::{cal_print_time, fix_board, parse};

    pub fn solve(file: String) -> u64 {
        let mut grid = parse(&file);
        fix_board(&mut grid);
        cal_print_time(&grid)
    }
}

pub mod part2 {
    pub fn solve(_file: String) -> u64 {
        0
    }
}

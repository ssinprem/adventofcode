use grid::Grid;

pub fn parse(file: &str) -> Grid<bool> {
    let mut grid = Grid::new(0, 0);
    file.lines().for_each(|line| {
        grid.push_row(line.chars().map(|c| matches!(c, '#')).collect());
    });
    grid
}

pub mod part1 {
    use crate::parse;

    pub fn solve(file: String) -> usize {
        let grid = parse(&file);
        let (rows, cols) = (grid.rows(), grid.cols());

        let mut count = 0;
        for row in 0..rows - 1 {
            for col in 0..cols - 1 {
                let max_size = (rows - row).min(cols - col);
                if let Some(top_left) = grid.get(row, col)
                    && *top_left
                {
                    for size in 1..max_size {
                        if [(0, size), (size, 0), (size, size)]
                            .iter()
                            .all(|(dx, dy)| grid.get(row + dy, col + dx) == Some(&true))
                        {
                            count += 1;
                        }
                    }
                }
            }
        }
        count
    }
}

pub mod part2 {
    use crate::parse;

    pub fn solve(file: String) -> usize {
        let grid = parse(&file);
        let (rows, cols) = (grid.rows(), grid.cols());

        let mut count = 0;

        //  sx,sy = (3,1)
        //  # (0,0)        x       , y
        //     # (3,1)     x+sx    , y+sy
        //
        // # (-1,3)        x-sy    , y+sx
        //    # (1,4)      x+sx-sy , y+sx+sy
        for row in 0..rows - 1 {
            for col in 0..cols - 1 {
                if let Some(top) = grid.get(row, col)
                    && *top
                {
                    for sy in 0..(rows - row) as isize {
                        for sx in 1..(cols - col) as isize {
                            if [(sx, sy), (sx - sy, sx + sy), (-sy, sx)]
                                .iter()
                                .all(|(dx, dy)| {
                                    grid.get(
                                        (row as isize + dy) as usize,
                                        (col as isize + dx) as usize,
                                    ) == Some(&true)
                                })
                            {
                                count += 1;
                            }
                        }
                    }
                }
            }
        }
        count
    }
}

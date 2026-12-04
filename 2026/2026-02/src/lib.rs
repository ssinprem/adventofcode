pub fn parse(file: String) -> Vec<char> {
    file.chars().collect()
}

pub mod part1 {
    use crate::parse;

    const WAY_POINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

    pub fn solve(file: String) -> usize {
        let program = parse(file);

        let mut pos = 0;
        for target in program {
            pos += 1;
            while WAY_POINTS[pos % WAY_POINTS.len()] != target {
                pos += 1
            }
        }

        pos
    }
}

pub mod part2 {
    use crate::parse;

    const WAY_POINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
    const SORTING: [char; 6] = ['r', 'v', 'b', 'g', 'y', 'o'];

    pub fn solve(file: String) -> usize {
        let mut program = parse(file);
        program.sort_by_key(|c| SORTING.iter().position(|wp| wp == c));
        let mut pos = 0;
        for target in program {
            pos += 1;
            while WAY_POINTS[pos % WAY_POINTS.len()] != target {
                pos += 1
            }
        }

        pos
    }
}

pub fn parse(file: String) -> Vec<char> {
    file.chars().collect()
}

pub mod part1 {
    use crate::parse;

    const WAY_POINTS: [char;6] = ['r','o','y','g','b','v'];

    pub fn solve(file: String) -> usize {
        let program = parse(file);

        let mut pos = 0;
        for target in program {
            pos+=1;
            while WAY_POINTS[pos % WAY_POINTS.len()] != target { pos += 1 }
        }

        pos
    }
}

pub mod part2 {
    pub fn solve(_file: String) -> u64 {
        0
    }
}

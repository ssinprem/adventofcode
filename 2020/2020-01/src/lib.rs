pub fn parse(file: String) -> Vec<u64> {
    file.lines()
        .map(|line| line.parse::<u64>().unwrap())
        .collect()
}

pub mod part1 {
    use crate::parse;
    use itertools::Itertools;

    pub fn solve(file: String) -> u64 {
        let list = parse(file);

        if let Some(pair) = list
            .iter()
            .combinations(2)
            .find(|pairs| pairs.iter().copied().sum::<u64>() == 2020)
        {
            pair.into_iter().product()
        } else {
            0
        }
    }
}

pub mod part2 {
    use crate::parse;
    use itertools::Itertools;

    pub fn solve(file: String) -> u64 {
        let list = parse(file);

        if let Some(set) = list
            .iter()
            .combinations(3)
            .find(|set| set.iter().copied().sum::<u64>() == 2020)
        {
            set.into_iter().product()
        } else {
            0
        }
    }
}

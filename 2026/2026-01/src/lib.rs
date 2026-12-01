pub mod part1 {
    use std::{cmp::Reverse, collections::HashSet};

    pub fn solve(file: String) -> u64 {
        let list = file
            .lines()
            .map(|line| line.parse::<u64>().unwrap())
            .collect::<Vec<_>>();
        let nums = list.iter().collect::<HashSet<_>>();
        let mut counts = Vec::new();
        for n in nums {
            counts.push((list.iter().filter(|l| l == &n).count(), *n));
        }

        counts.sort_by_key(|(cnt, _)| Reverse(*cnt));
        counts.iter().take(3).map(|(_, n)| *n).product()
    }
}

pub mod part2 {
    use std::collections::HashSet;

    pub fn solve(file: String) -> u64 {
        let list = file
            .lines()
            .map(|line| line.parse::<u64>().unwrap())
            .collect::<Vec<_>>();
        let nums = list.iter().collect::<HashSet<_>>();
        let mut counts = Vec::new();
        for n in nums {
            counts.push((list.iter().filter(|l| l == &n).count(), *n));
        }

        counts.sort_by_key(|(cnt, _)| *cnt);
        counts.iter().take(3).map(|(_, n)| *n).product()
    }
}

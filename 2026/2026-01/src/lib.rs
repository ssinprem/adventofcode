fn parse(file: String) -> Vec<u64> {
    file
        .lines()
        .map(|line| line.parse::<u64>().unwrap())
        .collect()
}

fn count(list: Vec<u64>) -> Vec<(usize, u64)> {
    use std::collections::HashSet;
    let nums = list.iter().collect::<HashSet<_>>();
    let mut counts = Vec::new();
    for n in nums {
        counts.push((list.iter().filter(|l| l == &n).count(), *n));
    }
    counts
}

pub mod part1 {
    use crate::{count, parse};

    pub fn solve(file: String) -> u64 {
        let list = parse(file);
        let mut counts = count(list);
        counts.sort_by_key(|(cnt, _)| *cnt);
        counts.reverse();
        counts.iter().take(3).map(|(_, n)| *n).product()
    }
}

pub mod part2 {
    use crate::{count, parse};

    pub fn solve(file: String) -> u64 {
        let list = parse(file);
        let mut counts = count(list);
        counts.sort_by_key(|(cnt, _)| *cnt);
        counts.iter().take(3).map(|(_, n)| *n).product()
    }
}

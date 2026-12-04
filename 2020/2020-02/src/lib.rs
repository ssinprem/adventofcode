pub mod part1 {
    pub fn solve(file: String) -> usize {
        let regex = regex::Regex::new(r"(\d+)-(\d+) (\w): (\w+)").unwrap();

        file.lines()
            .filter(|line| {
                if let Some(cap) = regex.captures(line)
                    && let Some(less) = cap.get(1)
                    && let Ok(less) = less.as_str().parse::<usize>()
                    && let Some(most) = cap.get(2)
                    && let Ok(most) = most.as_str().parse::<usize>()
                    && let Some(target) = cap.get(3)
                    && let Some(target) = target.as_str().chars().next()
                    && let Some(text) = cap.get(4)
                    && let text = text.as_str()
                {
                    let cnt = text.chars().filter(|c| c == &target).count();
                    (less..=most).contains(&cnt)
                } else {
                    false
                }
            })
            .count()
    }
}

pub mod part2 {
    pub fn solve(file: String) -> usize {
        let regex = regex::Regex::new(r"(\d+)-(\d+) (\w): (\w+)").unwrap();

        file.lines()
            .filter(|line| {
                if let Some(cap) = regex.captures(line)
                    && let Some(first) = cap.get(1)
                    && let Ok(first) = first.as_str().parse::<usize>()
                    && let Some(second) = cap.get(2)
                    && let Ok(second) = second.as_str().parse::<usize>()
                    && let Some(target) = cap.get(3)
                    && let Some(target) = target.as_str().chars().next()
                    && let Some(text) = cap.get(4)
                    && let text = text.as_str()
                    && let Some(a) = text.chars().nth(first - 1)
                    && let Some(b) = text.chars().nth(second - 1)
                {
                    (a == target && b != target) || (a != target && b == target)
                } else {
                    false
                }
            })
            .count()
    }
}

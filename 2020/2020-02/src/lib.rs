struct Entry {
    a: usize,
    b: usize,
    target: char,
    password: String,
}

fn parse(line: &str) -> Option<Entry> {
    let regex = regex::Regex::new(r"(\d+)-(\d+) (\w): (\w+)").unwrap();

    let cap = regex.captures(line)?;
    let a = cap.get(1)?;
    let a = a.as_str().parse::<usize>().ok()?;
    let b = cap.get(2)?;
    let b = b.as_str().parse::<usize>().ok()?;
    let target = cap.get(3)?;
    let target = target.as_str().chars().next()?;
    let password = cap.get(4)?;
    let password = password.as_str().to_string();

    Some(Entry {
        a,
        b,
        target,
        password,
    })
}

pub mod part1 {
    use crate::parse;

    pub fn solve(file: String) -> usize {
        file.lines()
            .filter_map(parse)
            .filter(|e| {
                (e.a..=e.b).contains(&e.password.chars().filter(|c| c == &e.target).count())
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

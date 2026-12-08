use std::collections::HashMap;

pub enum Pos {
    At(isize, isize),
    Offset(String, isize, isize),
    Between(String, String),
}

pub fn parse(file: String) -> HashMap<String, Pos> {
    let regex = regex::Regex::new(r"(\w+) is (?:(?:at (\d+),(\d+))|(?:([-+0-9]+),([-+0-9]+) from (\w+))|(?:between (\w+) and (\w+)))").unwrap();
    file.lines()
        .map(|line| {
            let cap = regex.captures(line).unwrap();
            let node = cap.get(1).unwrap().as_str().to_string();
            let val = if let Some(x) = cap.get(2)
                && let Some(y) = cap.get(3)
                && let Ok(x) = x.as_str().parse::<isize>()
                && let Ok(y) = y.as_str().parse::<isize>()
            {
                Pos::At(x, y)
            } else if let Some(dx) = cap.get(4)
                && let Some(dy) = cap.get(5)
                && let Some(target) = cap.get(6)
                && let Ok(dx) = dx.as_str().parse::<isize>()
                && let Ok(dy) = dy.as_str().parse::<isize>()
                && let target = target.as_str().to_string()
            {
                Pos::Offset(target, dx, dy)
            } else if let Some(a) = cap.get(7)
                && let Some(b) = cap.get(8)
                && let a = a.as_str().to_string()
                && let b = b.as_str().to_string()
            {
                Pos::Between(a, b)
            } else {
                unreachable!()
            };
            (node, val)
        })
        .collect()
}

pub mod part1 {
    use std::collections::HashMap;

    use crate::{Pos, parse};

    pub fn solve(file: String) -> (isize, isize) {
        let mut values = HashMap::new();
        let conditions = parse(file);

        while !values.contains_key(&"SHOVEL".to_string()) {
            for (target, cond) in &conditions {
                if values.contains_key(&target) {
                    continue;
                }
                match cond {
                    Pos::At(x, y) => {
                        values.insert(target, (*x, *y));
                    }
                    Pos::Offset(from, dx, dy) => {
                        if let Some((x, y)) = values.get(from) {
                            values.insert(target, (*x + *dx, *y + *dy));
                        }
                    }
                    Pos::Between(a, b) => {
                        if let Some((x1, y1)) = values.get(a)
                            && let Some((x2, y2)) = values.get(b)
                        {
                            values.insert(target, ((x1 + x2) / 2, (y1 + y2) / 2));
                        }
                    }
                }
            }
        }
        *values.get(&"SHOVEL".to_string()).unwrap()
    }
}

pub mod part2 {
    pub fn solve(_file: String) -> u64 {
        0
    }
}

use std::collections::HashMap;

#[derive(Debug)]
pub enum Cond {
    At(String, isize, isize),
    Offset(String, String, isize, isize),
    Between(String, String, String),
}

pub fn parse(file: String) -> Vec<Cond> {
    let regex = regex::Regex::new(r"(\w+) is (?:(?:at ([-0-9]+),([-0-9]+))|(?:([-+0-9]+),([-+0-9]+) from (\w+))|(?:between (\w+) and (\w+)))").unwrap();
    file.lines()
        .map(|line| {
            let cap = regex.captures(line).unwrap();
            let node = cap.get(1).unwrap().as_str().to_string();
            if let Some(x) = cap.get(2)
                && let Some(y) = cap.get(3)
                && let Ok(x) = x.as_str().parse::<isize>()
                && let Ok(y) = y.as_str().parse::<isize>()
            {
                Cond::At(node, x, y)
            } else if let Some(dx) = cap.get(4)
                && let Some(dy) = cap.get(5)
                && let Some(target) = cap.get(6)
                && let Ok(dx) = dx.as_str().parse::<isize>()
                && let Ok(dy) = dy.as_str().parse::<isize>()
                && let target = target.as_str().to_string()
            {
                Cond::Offset(node, target, dx, dy)
            } else if let Some(a) = cap.get(7)
                && let Some(b) = cap.get(8)
                && let a = a.as_str().to_string()
                && let b = b.as_str().to_string()
            {
                Cond::Between(node, a, b)
            } else {
                unreachable!()
            }
        })
        .collect()
}

pub fn try_solve(values: &mut HashMap<String, (isize, isize)>, conditions: &[Cond]) -> bool {
    for cond in conditions {
        match cond {
            Cond::At(node, x, y) => {
                if values.contains_key(node) {
                    continue;
                }

                if values.insert(node.to_string(), (*x, *y)).is_none() {
                    // println!("{node:8}  {cond:?}");
                }
            }
            Cond::Offset(node, from, dx, dy) => {
                if [from, node].iter().all(|n| values.contains_key(*n)) {
                    continue;
                }

                if let Some((x, y)) = values.get(from)
                    && values
                        .insert(node.to_string(), (*x + *dx, *y + *dy))
                        .is_none()
                {
                    // println!("{node:8}  {cond:?}");
                }

                if let Some((x, y)) = values.get(node)
                    && values
                        .insert(from.to_string(), (*x - *dx, *y - *dy))
                        .is_none()
                {
                    // println!("{from:8}  {cond:?}");
                }
            }
            Cond::Between(node, a, b) => {
                if [node, a, b].iter().all(|n| values.contains_key(*n)) {
                    continue;
                }

                // know a and b   find v
                if let Some((ax, ay)) = values.get(a)
                    && let Some((bx, by)) = values.get(b)
                    && !values.contains_key(node)
                    && values
                        .insert(node.to_string(), ((ax + bx) / 2, (ay + by) / 2))
                        .is_none()
                {
                    println!("{node:8}  {cond:?}");
                }
                // know v and a   find b
                if let Some((vx, vy)) = values.get(node)
                    && let Some((ax, ay)) = values.get(a)
                    && !values.contains_key(b)
                    && values
                        .insert(b.to_string(), ((2 * vx - ax), (2 * vy - ay)))
                        .is_none()
                {
                    // println!("{b:8}  {cond:?}");
                }

                // know v and b   find a
                if let Some((vx, vy)) = values.get(node)
                    && let Some((bx, by)) = values.get(b)
                    && !values.contains_key(a)
                    && values
                        .insert(a.to_string(), ((2 * vx - bx), (2 * vy - by)))
                        .is_none()
                {
                    // println!("{a:8}  {cond:?}");
                }
            }
        }
    }
    true
}
pub mod part1 {
    use std::collections::HashMap;

    use crate::{parse, try_solve};

    pub fn solve(file: String, target: &String) -> (isize, isize) {
        let mut values = HashMap::new();
        let conditions = parse(file);
        while !values.contains_key(target) {
            let before = values.len();
            try_solve(&mut values, &conditions);
            if values.len() == before {
                // panic!("no progress: {target} unreachable ({} nodes was known)",values.len());
                break;
            }
        }
        if let Some(value) = values.get(target) {
            return *value;
        }
        (0, 0)
    }
}

pub mod part2 {
    use crate::{Cond, parse};
    use nalgebra::DMatrix;
    use std::collections::{HashMap, HashSet};

    pub fn solve(file: String, target: &String) -> (isize, isize) {
        let conditions = parse(file);
        let mut id = HashSet::new();
        for c in &conditions {
            let names = match c {
                Cond::At(node, ..) => vec![node],
                Cond::Offset(node, from, ..) => vec![node, from],
                Cond::Between(node, a, b) => vec![node, a, b],
            };
            for name in names {
                id.insert(name.to_string());
            }
        }
        let id = id
            .into_iter()
            .enumerate()
            .map(|(id, name)| (name, id))
            .collect::<HashMap<_, _>>();
        // convert condition to equaltion
        //  At     n            = xy
        // From    n            = f + xy
        //         n -f         = xy
        // Between n            = (a + b) / 2
        //        2n -a -b      = 0
        let mut var = DMatrix::<f64>::zeros(conditions.len(), id.len());
        let mut con = DMatrix::<f64>::zeros(conditions.len(), 2);
        for (row, cond) in conditions.iter().enumerate() {
            match cond {
                Cond::At(n, x, y) => {
                    let nid = *id.get(n).unwrap();
                    var[(row, nid)] += 1.0;
                    con[(row, 0)] = *x as f64;
                    con[(row, 1)] = *y as f64;
                }
                Cond::Offset(n, f, dx, dy) => {
                    let nid = *id.get(n).unwrap();
                    let fid = *id.get(f).unwrap();
                    var[(row, nid)] += 1.0;
                    var[(row, fid)] -= 1.0;
                    con[(row, 0)] = *dx as f64;
                    con[(row, 1)] = *dy as f64;
                }
                Cond::Between(n, a, b) => {
                    let nid = *id.get(n).unwrap();
                    let aid = *id.get(a).unwrap();
                    let bid = *id.get(b).unwrap();
                    var[(row, nid)] += 2.0;
                    var[(row, aid)] -= 1.0;
                    var[(row, bid)] -= 1.0;
                }
            }
        }

        // Solve Matrix to find variable value
        let sol = var.svd(true, true).solve(&con, 1e-9).unwrap();
        let target_id = id[target];
        let x = sol[(target_id, 0)].round() as isize;
        let y = sol[(target_id, 1)].round() as isize;
        (x, y)
    }
}

#[derive(Clone, Copy)]
pub enum Op {
    APlusB(i64),
    BMinusA(i64),
}

#[derive(Clone, Copy)]
pub enum Cond {
    None,
    Less(i64),
    More(i64),
}

pub fn parse(file: String) -> Vec<(Op, Cond)> {
    file.lines()
        .map(|line| {
            let line = line.strip_prefix("acc = ").unwrap();
            let mut cond = Cond::None;
            let op_str = if line.contains(" if ") {
                let (op, cond_str) = line.split_once(" if ").unwrap();

                let cond_str = cond_str.strip_prefix("acc ").unwrap();
                let (cond_op, cond_num) = cond_str.split_once(" ").unwrap();
                cond = match cond_op {
                    "<" => Cond::Less(cond_num.parse::<i64>().unwrap()),
                    ">" => Cond::More(cond_num.parse::<i64>().unwrap()),
                    _ => unreachable!(),
                };

                op
            } else {
                line
            };

            let array = op_str.split_whitespace().collect::<Vec<&str>>();
            let op = match (array[0], array[1], array[2]) {
                ("acc", "+", b) => Op::APlusB(b.parse::<i64>().unwrap()),
                (b, "-", "acc") => Op::BMinusA(b.parse::<i64>().unwrap()),
                _ => unimplemented!(),
            };

            (op, cond)
        })
        .collect()
}

pub mod part1 {
    use crate::{Cond, Op, parse};

    pub fn solve(file: String, start: i64) -> i64 {
        let mut value = start;
        let ops = parse(file);

        for (op, cond) in ops {
            if let Cond::Less(n) = cond
                && value >= n
            {
                continue;
            } else if let Cond::More(n) = cond
                && value <= n
            {
                continue;
            }

            if let Op::APlusB(b) = op {
                value += b;
            } else if let Op::BMinusA(b) = op {
                value = b - value;
            } else {
                unreachable!()
            }
        }

        value
    }
}

pub mod part2 {
    use std::collections::{HashSet, VecDeque};

use crate::{Cond, Op, parse, part1};

    pub fn solve(file: String, target: i64) -> usize {
        let ops = parse(file.to_string());

        let mut stack = VecDeque::new();
        let mut history = HashSet::new();
        let mut result = HashSet::new();
        stack.push_back((target, ops.len()-1));
        while let Some((value, step)) = stack.pop_back() {
            let (op, cond) = ops[step];
            let new_value = match op {
                Op::APlusB(b) => {
                    value - b
                },
                Op::BMinusA(b) => {
                    b - value
                }
            };
            if step > 0 {
                if history.insert((new_value, step-1)) {
                    stack.push_back((new_value, step-1));
                }
                if let Cond::More(n) = cond
                && value <= n
                && history.insert((value, step-1))
                {
                    stack.push_back((value, step-1));
                }
                else if let Cond::Less(n) = cond
                && value >= n
                && history.insert((value, step-1))
                {
                    stack.push_back((value, step-1));
                }
            } else if new_value > 0 {
                println!("{} {}", stack.len(), result.len());
                if part1::solve(file.to_string(), new_value) == target {
                    result.insert(new_value);
                }
                if ! matches!(cond, Cond::None)
                && part1::solve(file.to_string(), value) == target
                {
                    result.insert(value);
                }
            }
        }
        result.len()
    }
}

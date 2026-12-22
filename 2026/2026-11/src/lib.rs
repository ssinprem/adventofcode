pub enum Op {
    APlusB(i64),
    AMinusB(i64),
    BMinusA(i64),
}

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
                ("acc", "-", b) => Op::AMinusB(b.parse::<i64>().unwrap()),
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
            } else if let Op::AMinusB(b) = op {
                value -= b;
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
    use crate::part1;

    pub fn solve(file: String, target: i64) -> usize {
        (0..1_000)
            .filter(|start| part1::solve(file.to_string(), *start) == target)
            .count()
    }
}

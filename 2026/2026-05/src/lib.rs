use core::fmt;

#[derive(Debug)]
pub enum Button {
    Num(usize),
    Mul(usize),
    Div(usize),
    Change(usize, usize),
    Oct,
    Bksp,
}

impl fmt::Display for Button {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Button::Num(n) => write!(f, "[{n}]"),
            Button::Mul(n) => write!(f, "[*{n}]"),
            Button::Div(n) => write!(f, "[/{n}]"),
            Button::Change(a, b) => write!(f, "[{a}->{b}]"),
            Button::Oct => write!(f, "[oct]"),
            Button::Bksp => write!(f, "[bksp]"),
        }
    }
}

pub fn parse(file: String) -> Vec<Button> {
    file.split_whitespace()
        .map(|text| {
            let text = text.strip_prefix("[").expect("cannot find '['");
            let text = text.strip_suffix("]").expect("cannot find ']'");
            match text {
                t if t.starts_with("*") => Button::Mul(
                    t.strip_prefix("*")
                        .expect("cannot cut prefix")
                        .parse::<usize>()
                        .expect("cannot parse"),
                ),
                t if t.starts_with("/") => Button::Div(
                    t.strip_prefix("/")
                        .expect("cannot cut prefix")
                        .parse::<usize>()
                        .expect("cannot parse"),
                ),
                t if t.contains("->") => {
                    let (a, b) = t.split_once("->").expect("cannot split_once");
                    Button::Change(
                        a.parse::<usize>().expect("cannot parse"),
                        b.parse::<usize>().expect("cannot parse"),
                    )
                }
                "oct" => Button::Oct,
                "bksp" => Button::Bksp,
                t if t.len() == 1 => Button::Num(t.parse::<usize>().expect("cannot parse")),
                _ => unreachable!(),
            }
        })
        .collect()
}

pub fn press(num: usize, button: &Button) -> usize {
    match button {
        Button::Num(n) => num * 10 + n,
        Button::Mul(n) => num * n,
        Button::Div(n) => num / n,
        Button::Bksp => num / 10,
        Button::Change(a, b) => num
            .to_string()
            .chars()
            .map(|c| {
                if c == (b'0' + *a as u8) as char {
                    (b'0' + *b as u8) as char
                } else {
                    c
                }
            })
            .collect::<String>()
            .parse::<usize>()
            .expect("cannot parse"),
        Button::Oct => format!("{num:o}").parse::<usize>().expect("cannot parse"),
    }
}

pub mod part1 {
    use std::collections::HashSet;

    use crate::{parse, press};
    use itertools::Itertools;

    pub fn solve(file: String) -> usize {
        let buttons = parse(file);
        let mut results = HashSet::new();

        for max_press in 0..=3 {
            for set in (0..max_press)
                .map(|_| buttons.iter())
                .multi_cartesian_product()
            {
                let mut value = 0;
                for button in &set {
                    value = press(value, button);
                }
                results.insert(value);
            }
        }

        results.iter().sum::<usize>()
    }
}

pub mod part2 {
    use std::collections::HashSet;

    use crate::{parse, press};

    pub fn solve(file: String) -> usize {
        let buttons = parse(file);

        let mut results = HashSet::new();
        let mut stack = vec![0];

        while let Some(value) = stack.pop() {
            // if exceed 4 digit, ignore it
            if value > 9999 {
                continue;
            }
            if !results.insert(value) {
                continue;
            }
            for button in &buttons {
                stack.push(press(value, button));
            }
        }

        results.iter().sum()
    }
}

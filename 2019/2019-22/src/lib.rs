#[derive(PartialEq)]
pub enum Order {
    DealNewStack,
    DealWithInc(usize),
    Cut(isize),
}

pub fn parse(file: String) -> Vec<Order> {
    let regex_cut = regex::Regex::new(r"cut ([-0-9]+)").unwrap();
    let regex_deal_inc = regex::Regex::new(r"deal with increment (\d+)").unwrap();
    file.lines()
        .map(|line| {
            if let Some(cap) = regex_cut.captures(line)
                && let Some(matched) = cap.get(1)
                && let Ok(n) = matched.as_str().parse::<isize>()
            {
                Order::Cut(n)
            } else if let Some(cap) = regex_deal_inc.captures(line)
                && let Some(matched) = cap.get(1)
                && let Ok(n) = matched.as_str().parse::<usize>()
            {
                Order::DealWithInc(n)
            } else if line == "deal into new stack" {
                Order::DealNewStack
            } else {
                unreachable!()
            }
        })
        .collect()
}

pub fn do_order(cards: &mut Vec<usize>, order: &Order) {
    let len = cards.len();
    if order == &Order::DealNewStack {
        cards.reverse();
    } else if let Order::DealWithInc(n) = order {
        let mut new_stack = vec![0; len];
        let mut i = 0;
        for c in cards.clone() {
            new_stack[i] = c;
            i = (i + n) % len;
        }
        *cards = new_stack.into_iter().collect();
    } else if let Order::Cut(n) = order {
        let n = if *n > 0 {
            *n as usize
        } else {
            (cards.len() as isize + *n) as usize
        };
        let (front, back) = cards.split_at(n);
        let mut back = back.to_vec();
        back.extend_from_slice(front);

        *cards = back;
    } else {
        unreachable!()
    }
}

pub mod part1 {
    use crate::{do_order, parse};

    pub fn solve(file: String, card_nums: usize, find_card: Option<usize>) -> Vec<usize> {
        let orders = parse(file);
        let mut cards = (0..card_nums).collect::<Vec<usize>>();

        for order in orders {
            do_order(&mut cards, &order);
        }

        if let Some(card) = find_card {
            vec![cards.iter().position(|&c| c == card).unwrap()]
        } else {
            cards
        }
    }
}

pub mod part2 {
    pub fn solve(_file: String) -> u64 {
        0
    }
}

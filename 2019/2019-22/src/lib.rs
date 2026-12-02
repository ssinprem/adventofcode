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
    use crate::{Order, parse};

    pub fn solve(
        file: String,
        card_nums: u128,
        times: u128,
        card_at: u128,
    ) -> u128 {
        let orders = parse(file);
        
        let pow = |mut x: u128, mut e: u128| -> u128 {
            let mut result = 1;
            while e > 0 {
                if e & 1 == 1 { result = result * x % card_nums; }
                x = x * x % card_nums;
                e >>= 1;
            }
            result
        };

        let shuffle = |mut pos: u128| -> u128 {
            for order in &orders {
                pos = match order {
                    &Order::DealNewStack => card_nums - 1 - pos,
                    &Order::DealWithInc(k) => pos * (k as u128) % card_nums,
                    &Order::Cut(k) => {
                        let k = if k > 0 {
                            k as u128
                        } else {
                            (card_nums as isize + k) as u128
                        };
                        (pos + card_nums - k as u128) % card_nums
                    }
                }
            }
            pos
        };

        let b = shuffle(0);
        let a = (shuffle(1) + card_nums - b) % card_nums;

        let (mut total_a, mut total_b) = (1, 0);
        let (mut step_a, mut step_b) = (a, b);
        let mut m = times;
        while m > 0 {
            if m & 1 == 1 {
                total_b = (step_a * total_b + step_b) % card_nums;
                total_a = step_a * total_a % card_nums;
            }
            step_b = (step_a * step_b + step_b) % card_nums;
            step_a = step_a * step_a % card_nums;
            m >>= 1;
        }
        
        let a_inverse = pow(total_a, card_nums - 2);
        (card_at + card_nums - total_b) % card_nums * a_inverse % card_nums

    }
}

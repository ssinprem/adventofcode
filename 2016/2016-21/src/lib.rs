pub mod part1 {
    use regex::Regex;
    pub fn solve(file: String, init: String) -> String {
        let mut chars = init.chars().collect::<Vec<char>>();

        let regex_swap_pos  = Regex::new(r"swap position (\d+) with position (\d+)")
            .unwrap();
        let regex_swap_let  = Regex::new(r"swap letter (\w) with letter (\w)")
            .unwrap();
        let regex_rotate_lr  = Regex::new(r"rotate (left|right) (\d+) step")
            .unwrap();
        let regex_rotate_letter  = Regex::new(r"rotate based on position of letter (\w)")
            .unwrap();
        let regex_reverse  = Regex::new(r"reverse positions (\d+) through (\d+)")
            .unwrap();
        let regex_move  = Regex::new(r"move position (\d+) to position (\d+)")
            .unwrap();

        for step in file.lines() {
            if let Some(cap) = regex_swap_pos.captures(step)
            && let Some(a) = cap.get(1)
            && let Ok(a) = a.as_str().parse::<usize>()
            && let Some(b) = cap.get(2)
            && let Ok(b) = b.as_str().parse::<usize>()
            {
                chars.swap(a, b);
            }
            else if let Some(cap) = regex_swap_let.captures(step)
            && let Some(a) = cap.get(1)
            && let Some(a) = a.as_str().chars().next()
            && let Some(a) = chars.iter().position(|&c| c==a)
            && let Some(b) = cap.get(2)
            && let Some(b) = b.as_str().chars().next()
            && let Some(b) = chars.iter().position(|&c| c==b)
            {
                chars.swap(a, b);
            }
            else if let Some(cap) = regex_rotate_lr.captures(step)
            && let Some(dir) = cap.get(1)
            && let dir = dir.as_str()
            && let Some(n) = cap.get(2)
            && let Ok(n) = n.as_str().parse::<usize>()
            {
                let len = chars.len();
                if len > 0 {
                    if dir == "right" {
                        chars.rotate_right(n % len);
                    } else if dir == "left" {
                        chars.rotate_left(n % len);
                    } else {
                        unreachable!();
                    }
                }
            }
            else if let Some(cap) = regex_rotate_letter.captures(step)
            && let Some(a) = cap.get(1)
            && let Some(a) = a.as_str().chars().next()
            && let Some(a) = chars.iter().position(|&c| c==a)
            {
                let rot = 1 + a + if a >= 4 { 1 } else { 0 };
                let len = chars.len();
                if len > 0 {
                    chars.rotate_right(rot % len);
                }
            }
            else if let Some(cap) = regex_reverse.captures(step)
            && let Some(a) = cap.get(1)
            && let Ok(a) = a.as_str().parse::<usize>()
            && let Some(b) = cap.get(2)
            && let Ok(b) = b.as_str().parse::<usize>()
            {
                chars[a..=b].reverse();
            }
            else if let Some(cap) = regex_move.captures(step)
            && let Some(a) = cap.get(1)
            && let Ok(a) = a.as_str().parse::<usize>()
            && let Some(b) = cap.get(2)
            && let Ok(b) = b.as_str().parse::<usize>()
            {
                let target = chars.remove(a);
                chars.insert(b, target);
            } else {
                unreachable!();
            }
        }
        
        chars.into_iter().collect::<String>()
    }
}

pub mod part2 {
    use regex::Regex;
    pub fn solve(file: String, init: String) -> String {
        let mut chars = init.chars().collect::<Vec<char>>();
        let regex_swap_pos = Regex::new(r"swap position (\d+) with position (\d+)")
            .unwrap();
        let regex_swap_let = Regex::new(r"swap letter (\w) with letter (\w)")
            .unwrap();
        let regex_rotate_lr = Regex::new(r"rotate (left|right) (\d+) step")
            .unwrap();
        let regex_rotate_letter = Regex::new(r"rotate based on position of letter (\w)")
            .unwrap();
        let regex_reverse = Regex::new(r"reverse positions (\d+) through (\d+)")
            .unwrap();
        let regex_move = Regex::new(r"move position (\d+) to position (\d+)")
            .unwrap();
        for step in file.lines().filter(|l| !l.trim().is_empty()).rev() {
            if let Some(cap) = regex_swap_pos.captures(step)
            && let Some(a) = cap.get(1)
            && let Ok(a) = a.as_str().parse::<usize>()
            && let Some(b) = cap.get(2)
            && let Ok(b) = b.as_str().parse::<usize>()
            {
                chars.swap(a, b);
            }
            else if let Some(cap) = regex_swap_let.captures(step)
            && let Some(a) = cap.get(1)
            && let Some(a) = a.as_str().chars().next()
            && let Some(a) = chars.iter().position(|&c| c==a)
            && let Some(b) = cap.get(2)
            && let Some(b) = b.as_str().chars().next()
            && let Some(b) = chars.iter().position(|&c| c==b)
            {
                chars.swap(a, b);
            }
            else if let Some(cap) = regex_rotate_lr.captures(step)
            && let Some(dir) = cap.get(1)
            && let dir = dir.as_str()
            && let Some(n) = cap.get(2)
            && let Ok(n) = n.as_str().parse::<usize>()
            {
                let len = chars.len();
                if len > 0 {
                    if dir == "right" {
                        chars.rotate_left(n % len);
                    } else if dir == "left" {
                        chars.rotate_right(n % len);
                    } else {
                        unreachable!();
                    }
                }
            }
            else if let Some(cap) = regex_rotate_letter.captures(step)
            && let Some(a) = cap.get(1)
            && let Some(target) = a.as_str().chars().next()
            {
                let mut cand = chars.clone();
                for _ in 0..chars.len() {
                    let mut test = cand.clone();
                    if let Some(pos) = test.iter().position(|&c| c == target) {
                        let rot = 1 + pos + if pos >= 4 { 1 } else { 0 };
                        let len = test.len();
                        if len > 0 {
                            test.rotate_right(rot % len);
                        }
                        if test == chars {
                            chars = cand;
                            break;
                        }
                    }
                    cand.rotate_left(1);
                }
            }
            else if let Some(cap) = regex_reverse.captures(step)
            && let Some(a) = cap.get(1)
            && let Ok(a) = a.as_str().parse::<usize>()
            && let Some(b) = cap.get(2)
            && let Ok(b) = b.as_str().parse::<usize>()
            {
                chars[a..=b].reverse();
            }
            else if let Some(cap) = regex_move.captures(step)
            && let Some(a) = cap.get(1)
            && let Ok(a) = a.as_str().parse::<usize>()
            && let Some(b) = cap.get(2)
            && let Ok(b) = b.as_str().parse::<usize>()
            {
                let target = chars.remove(b);
                chars.insert(a, target);
            } else {
                unreachable!();
            }
        }
        
        chars.into_iter().collect::<String>()
    }
}

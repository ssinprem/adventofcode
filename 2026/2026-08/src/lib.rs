pub fn parse(file: String) -> (String, usize, usize) {
    (
        file.lines()
            .next()
            .unwrap()
            .split_once(":")
            .unwrap()
            .1
            .trim()
            .to_string(),
        file.lines()
            .nth(1)
            .unwrap()
            .split_once(":")
            .unwrap()
            .1
            .trim()
            .parse::<usize>()
            .unwrap(),
        file.lines()
            .nth(2)
            .unwrap()
            .split_once(":")
            .unwrap()
            .1
            .trim()
            .parse::<usize>()
            .unwrap(),
    )
}

pub mod part1 {
    use crate::parse;

    pub fn solve(file: String) -> String {
        let (seed, pos, length) = parse(file);
        let mut text = seed;
        for i in 1.. {
            let take = text.chars().skip(i - 1).take(i).collect::<String>();
            let take = take.chars().rev().collect::<String>();
            text += take.as_str();

            if text.len() > pos + length {
                break;
            }
        }
        text.chars().skip(pos - 1).take(length).collect::<String>()
    }
}

pub mod part2 {
    use crate::parse;

    pub fn solve(file: String) -> String {
        fn char_at(seed: &[char], mut p: usize) -> char {
            let l = seed.len();
            while p >= l {
                let q = p - l;
                let m = ((8 * q + 1).isqrt() - 1) / 2;
                let j = q - m * (m + 1) / 2;
                p = 2 * m - j;
            }
            seed[p]
        }

        let (seed, pos, length) = parse(file);
        let seed = seed.chars().collect::<Vec<char>>();
        let pos = 100_000_000_000_000 + pos - 1;

        (pos..(pos + length)).map(|n| char_at(&seed, n)).collect()
    }
}

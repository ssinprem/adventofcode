pub fn get_barcode_len(code: &str) -> usize {
    for i in 1..code.len() {
        let set = code
            .chars()
            .collect::<Vec<char>>()
            .chunks(i)
            .map(|s| s.iter().collect())
            .collect::<Vec<String>>();

        // initial sample with size of '?'
        let mut sample = "?".repeat(i);
        for s in &set {
            let mut s = s.to_string();
            while s.len() < i {
                s += "?"
            }
            sample = sample
                .chars()
                .zip(s.chars())
                .map(|(a, b)| {
                    match (a, b) {
                        (a, b) if a == b => a,
                        (a, '?') => a,
                        ('?', b) => b,
                        _ => '#', // conflict
                    }
                })
                .collect();

            // have conflict stop for this size
            if sample.contains("#") {
                break;
            }
        }
        // without conflict return current size
        if !sample.contains("#") {
            // println!("{sample}  => {set:?}");
            return i;
        }
    }
    // in case not found repeat, let return full length
    code.len()
}

pub mod part1 {
    use crate::get_barcode_len;

    pub fn solve(file: String) -> usize {
        file.lines().map(get_barcode_len).sum()
    }
}

pub mod part2 {
    use crate::get_barcode_len;

    pub fn solve(file: String) -> usize {
        let long_str = file
            .split_whitespace()
            .map(|s| s.to_string())
            .collect::<Vec<String>>()
            .concat();
        get_barcode_len(&long_str)
    }
}

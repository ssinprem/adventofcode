pub mod part1 {
    use std::collections::HashMap;

    pub fn solve(file: String) -> usize {
        let org_memory = aoc_2019_09::parse(file.to_string());
        let mut map = HashMap::new();
        for y in 0..50 {
            for x in 0..50 {
                let input = vec![x, y];
                let mut pc = 0;
                let mut relative_base = 0;
                let mut memory = org_memory.clone();
                let output = aoc_2019_17::process(&mut memory, &mut pc, &mut relative_base, &input);

                if output == Some(vec![0]) {
                    map.insert((x, y), false);
                } else {
                    map.insert((x, y), true);
                }
            }
        }
        map.into_iter().filter(|(_k, v)| *v).count()
    }
}

pub mod part2 {
    pub fn solve(_file: String) -> u64 {
        0
    }
}

use std::collections::HashMap;

pub fn _display(map: &HashMap<(i128, i128), bool>) {
    let max_x = map.keys().map(|(x, _y)| *x).max().unwrap();
    let max_y = map.keys().map(|(_x, y)| *y).max().unwrap();

    for y in 0..=max_y {
        print!("{y:3} => ");
        for x in 0..=max_x {
            print!(
                "{}",
                if map.get(&(x, y)) == Some(&true) {
                    "#"
                } else {
                    "."
                }
            );
        }
        println!()
    }
}

pub fn is_beam(memory: &HashMap<usize, i128>, x: i128, y: i128) -> bool {
    let mut pc = 0;
    let mut relative_base = 0;
    let mut memory = memory.clone();
    let input = vec![x, y];
    let output = aoc_2019_17::process(&mut memory, &mut pc, &mut relative_base, &input);

    if let Some(v) = output {
        v != vec![0]
    } else {
        false
    }
}

pub mod part1 {
    use std::collections::HashMap;

    use crate::is_beam;

    pub fn solve(file: String) -> usize {
        let memory = aoc_2019_09::parse(file.to_string());
        let mut map = HashMap::new();
        for y in 0..50 {
            for x in 0..50 {
                if is_beam(&memory, x, y) {
                    map.insert((x, y), true);
                } else {
                    map.insert((x, y), false);
                }
            }
        }
        map.into_iter().filter(|(_k, v)| *v).count()
    }
}

pub mod part2 {
    use crate::is_beam;
    pub fn solve(file: String) -> i128 {
        let org_memory = aoc_2019_09::parse(file.to_string());

        const N: i128 = 100;
        let mut x = 0;
        for y in N.. {
            // find left-bottom
            while !is_beam(&org_memory, x, y) {
                x += 1;
            }
            // check right-top
            if is_beam(&org_memory, x + N - 1, y - (N - 1)) {
                return x * 10_000 + (y - (N - 1));
            }
        }
        0
    }
}

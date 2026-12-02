pub mod part1 {
    pub fn solve(file: String) -> u64 {
        let mut memory = aoc_2019_09::parse(file);

        let mut pc = 0;
        let mut relative_base = 0;
        // J = (!A || !B || !C) && D
        let input = [
            "NOT A J", // J = !A
            "NOT B T", // T = !B
            "OR T J",  // J = !A || !B
            "NOT C T", // T = !C
            "OR T J",  // J = !A || !B || !C
            "AND D J", // J = (!A || !B || !C) && D
            "WALK\n",
        ]
        .join("\n")
        .chars()
        .map(|char| char as i128)
        .collect::<Vec<i128>>();

        let output = aoc_2019_17::process(&mut memory, &mut pc, &mut relative_base, &input);
        let converted = output
            .clone()
            .unwrap()
            .iter()
            .map(|i| *i as u8 as char)
            .collect::<String>();

        println!("{converted}");

        *output.unwrap().last().unwrap() as u64
    }
}

pub mod part2 {
    pub fn solve(file: String) -> u64 {
        let mut memory = aoc_2019_09::parse(file);

        let mut pc = 0;
        let mut relative_base = 0;
        // J = (!A || !B || !C) && D && (E || H)
        let input = [
            "NOT A J", // J = !A
            "NOT B T", // T = !B
            "OR T J",  // J = !A || !B
            "NOT C T", // T = !C
            "OR T J",  // J = !A || !B || !C
            "AND D J", // J = (!A || !B || !C) && D
            "NOT E T", // T = !E
            "NOT T T", // T = E
            "OR H T",  // T = E || H
            "AND T J", // J = (!A || !B || !C) && D && (E || H)
            "RUN\n",
        ]
        .join("\n")
        .chars()
        .map(|char| char as i128)
        .collect::<Vec<i128>>();

        let output = aoc_2019_17::process(&mut memory, &mut pc, &mut relative_base, &input);
        let converted = output
            .clone()
            .unwrap()
            .iter()
            .map(|i| *i as u8 as char)
            .collect::<String>();

        println!("{converted}");

        *output.unwrap().last().unwrap() as u64
    }
}

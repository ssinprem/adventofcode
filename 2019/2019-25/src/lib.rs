pub fn play(file: &String) -> u64 {
    let mut memory = aoc_2019_09::parse(file.to_string());

    let mut pc = 0;
    let mut relative_base = 0;

    let mut input_str = String::new();
    let mut input = vec![10];
    loop {
        let output = aoc_2019_17::process(&mut memory, &mut pc, &mut relative_base, &input);

        let converted = output
            .clone()
            .unwrap()
            .iter()
            .map(|i| *i as u8 as char)
            .collect::<String>();

        println!("{converted}");
        input_str.clear();
        std::io::stdin().read_line(&mut input_str).unwrap();
        input = input_str.chars().map(|c| c as u8 as i128).collect();
        input_str.clear();
        if input.len() > 3 {
            match (input[0], input[1], input[2]) {
                (27, 91, 65) => input_str = "north\n".to_string(),
                (27, 91, 66) => input_str = "south\n".to_string(),
                (27, 91, 67) => input_str = "east\n".to_string(),
                (27, 91, 68) => input_str = "west\n".to_string(),
                _ => {}
            }
            if !input_str.is_empty() {
                input = input_str.chars().map(|c| c as u8 as i128).collect();
                input_str.clear();
            }
        }
    }
}

pub fn process(file: String, input: Vec<i128>) -> String {
    let mut memory = aoc_2019_09::parse(file);

    let mut pc = 0;
    let mut relative_base = 0;

    let output = aoc_2019_17::process(&mut memory, &mut pc, &mut relative_base, &input);
    let converted = output
        .clone()
        .unwrap()
        .iter()
        .map(|i| *i as u8 as char)
        .collect::<String>();

    // println!("{converted}");

    converted.lines().last().unwrap().to_string()
}
pub mod part1 {
    use crate::process;

    pub fn solve(file: String) -> String {
        /*
        +--------------------------+ +--------------------------+--------------------------+
        | Corridor                 | | Hallway                  | Gift Wrapping Center     |
        |                          | | - semiconductor <NEED>   | - infinite loop [TRAP]   |
        +------------+-------------+ +--------------------------+------------+-------------+
        | Passages                 |                            | Hot Chocolate Fountain   |
        |                          |   <----------------------> | - molten lava [TRAP]     |
        +------------+-------------+                            +------------+-------------+
        | Crew Quarters            |                                         |
        | - hypercube <NEED>       |                                         |
        +------------+-------------+                                         |
                                                                             |
        +------------+-------------+--------------------------+--------------+-----------+--------------------------+                          +--------------------------+
        | Warp Drive Maintenance   | Holodeck                 | Science Lab              | Hull Branch (START)      | <----------------------> | Stable                   |
        | - photons [TRAP]         | - antenna <NEED>         |                          |                          |                          |                          |
        +------------+-------------+------------+-------------+--------------------------+------------+-------------+                          +------------+-------------+
                     |                          |                                                     |                                                     |
        +------------+-------------+ +---------------------+  +--------------------------+------------+-------------+-----------------------+  +------------+-------------+
        | Navigation               | |  Kitchen            |  | Stick Bay                | Observatory              | Engineering           |  | Storage                  |
        | - escape pod [TRAP]      | | - spool of cat6     |  | - whirled peas           | - mouse <NEED>           | - shell               |  | - giant electromagnet    |
        |                          | |                     |  |                          |                          |                       |  |   [TRAP]                 |
        +------------+-------------+ +---------------------+  +--------------------------+--------------------------+-----------------------+  +------------+-------------+
        | Security Checkpoint      |                                                                                                           | Arcade                   |
        |                          |                                                                                                           | - hologram               |
        +------------+-------------+                                                                                                           +--------------------------+
        | Pressure-Sensitive Floor |
        | [GOAL]                   |
        +--------------------------+
         */

        // from manual play
        //  need to take item follow list and go through security room
        //  - semiconductor
        //  - hypercube
        //  - mouse
        //  - antenna
        process(
            file,
            [
                "south",
                "take mouse", // take from Observatory
                "north",
                "west",
                "north",
                "north",
                "west",
                "take semiconductor", // take from Hallway
                "east",
                "south",
                "west",
                "south",
                "take hypercube", // take from Crew Quarters
                "north",
                "east",
                "east",
                "south",
                "west",
                "take antenna", // take from Holodeck
                "west",
                "south",
                "south", // Go to check point
                "inv",
                "south\n",
            ]
            .join("\n")
            .chars()
            .map(|char| char as i128)
            .collect::<Vec<i128>>(),
        )
    }
}

use std::collections::HashMap;

pub fn process(
    memory: &mut HashMap<usize, i128>,
    pc: &mut usize,
    relative_base: &mut isize,
    input: &[i128],
) -> Option<Vec<i128>> {
    let mut output = vec![];
    let mut i = 0;
    let size = input.len();
    loop {
        let inst = memory.get(pc).expect("cannot access pc mem");
        let p1_mode = (inst / 100) % 10;
        let p2_mode = (inst / 1000) % 10;
        let p3_mode = (inst / 10000) % 10;

        let a_value = if ![1, 2, 4, 5, 6, 7, 8, 9].contains(&(inst % 100)) {
            0
        } else if p1_mode == 0 {
            let addr = *memory.get(&(*pc + 1)).unwrap() as usize;
            *memory.get(&addr).unwrap_or(&0)
        } else if p1_mode == 1 {
            *memory.get(&(*pc + 1)).unwrap_or(&0)
        } else if p1_mode == 2 {
            let offset = *memory.get(&(*pc + 1)).unwrap() as isize;
            *memory
                .get(&((*relative_base + offset) as usize))
                .unwrap_or(&0)
        } else {
            unreachable!()
        };
        let b_value = if ![1, 2, 5, 6, 7, 8].contains(&(inst % 100)) {
            0
        } else if p2_mode == 0 {
            let addr = *memory.get(&(*pc + 2)).unwrap() as usize;
            *memory.get(&addr).unwrap_or(&0)
        } else if p2_mode == 1 {
            *memory.get(&(*pc + 2)).unwrap_or(&0)
        } else if p2_mode == 2 {
            let offset = *memory.get(&(*pc + 2)).unwrap() as isize;
            *memory
                .get(&((*relative_base + offset) as usize))
                .unwrap_or(&0)
        } else {
            unreachable!()
        };

        let write_addr = if ![1, 2, 3, 7, 8].contains(&(inst % 100)) {
            0
        } else if inst % 100 == 3 {
            if p1_mode == 0 {
                *memory.get(&(*pc + 1)).unwrap() as usize
            } else if p1_mode == 2 {
                (*relative_base + (*memory.get(&(*pc + 1)).unwrap()) as isize) as usize
            } else {
                unreachable!()
            }
        } else {
            if p3_mode == 0 {
                *memory.get(&(*pc + 3)).unwrap() as usize
            } else if p3_mode == 2 {
                (*relative_base + (*memory.get(&(*pc + 3)).unwrap()) as isize) as usize
            } else {
                unreachable!()
            }
        };
        if inst % 100 == 1 {
            // Add
            let result = a_value + b_value;
            memory.insert(write_addr, result);
            *pc += 4;
        } else if inst % 100 == 2 {
            // Mul
            let result = a_value * b_value;
            memory.insert(write_addr, result);
            *pc += 4;
        } else if inst % 100 == 3 {
            // Input
            if i >= size {
                // unreachable!();
                return Some(output);
            }

            memory.insert(write_addr, input[i]);
            i += 1;
            *pc += 2;
        } else if inst % 100 == 4 {
            // Output
            *pc += 2;
            output.push(a_value);
            // output.push(format!("{a_value}"));
        } else if inst % 100 == 5 {
            // Jump if true
            if a_value != 0 {
                *pc = b_value as usize
            } else {
                *pc += 3;
            }
        } else if inst % 100 == 6 {
            // Jump if false
            if a_value == 0 {
                *pc = b_value as usize
            } else {
                *pc += 3;
            }
        } else if inst % 100 == 7 {
            // less than  ,, true put 1
            memory.insert(write_addr, if a_value < b_value { 1 } else { 0 });
            *pc += 4;
        } else if inst % 100 == 8 {
            // equal ,, true put 1
            memory.insert(write_addr, if a_value == b_value { 1 } else { 0 });
            *pc += 4;
        } else if inst % 100 == 9 {
            // move relative
            *relative_base += a_value as isize;
            *pc += 2;
        } else if inst % 100 == 99 {
            if !output.is_empty() {
                return Some(output);
            } else {
                return None;
            }
        } else {
            println!("Error: PC:{pc} INST:{inst}");
            unreachable!();
        }
    }
}

pub mod part1 {
    use std::collections::HashMap;

    use crate::process;

    pub fn solve(file: String) -> i128 {
        let original_memory = aoc_2019_09::parse(file);

        let mut pcs = Vec::new();
        let mut bases = Vec::new();
        let mut mems = Vec::new();
        let mut packages = HashMap::new();
        for i in 0..50 {
            pcs.push(0);
            bases.push(0);
            mems.push(original_memory.clone());
            // init instants for 50 machine send first input as id
            packages.insert(i, vec![i as i128]);
        }

        loop {
            for id in 0..50 {
                let input = if let Some(input) = packages.get_mut(&id)
                    && !input.is_empty()
                {
                    vec![input.remove(0)]
                } else {
                    vec![-1]
                };
                let output = process(&mut mems[id], &mut pcs[id], &mut bases[id], &input);
                if let Some(packets) = output
                    && !packets.is_empty()
                {
                    for pack in packets.chunks(3) {
                        if pack[0] == 255 {
                            return pack[2];
                        }
                        packages
                            .get_mut(&(pack[0] as usize))
                            .unwrap()
                            .extend_from_slice(&pack[1..]);
                    }
                }
            }
        }
    }
}

pub mod part2 {
    use std::collections::HashMap;

    use crate::process;

    pub fn solve(file: String) -> i128 {
        let original_memory = aoc_2019_09::parse(file);

        let mut pcs = Vec::new();
        let mut bases = Vec::new();
        let mut mems = Vec::new();
        let mut packages = HashMap::new();
        for i in 0..50 {
            pcs.push(0);
            bases.push(0);
            mems.push(original_memory.clone());
            // init instants for 50 machine send first input as id
            packages.insert(i, vec![i as i128]);
        }

        let mut last_y = None;
        let mut nat_packet: Option<(i128, i128)> = None;
        let mut loop_id = 0;
        loop {
            let (id, input) = if let Some((id, pack)) = packages
                .iter_mut()
                .find(|(_id, packets)| !packets.is_empty())
            {
                loop_id = 0;
                let pack = if pack.len() > 2 {
                    vec![pack.remove(0), pack.remove(0)]
                } else {
                    vec![pack.remove(0)]
                };
                if *id == 0 && pack.len() > 2 {
                    last_y = Some(pack[1]);
                }
                (*id, pack)
            } else if loop_id == 50
                && let Some(pack) = nat_packet
            {
                if Some(pack.1) == last_y {
                    return pack.1;
                }
                last_y = Some(pack.1);

                (0, vec![pack.0, pack.1])
            } else {
                loop_id += 1;
                (loop_id - 1, vec![-1])
            };

            let output = process(&mut mems[id], &mut pcs[id], &mut bases[id], &input);
            if let Some(packets) = output
                && !packets.is_empty()
            {
                for pack in packets.chunks(3) {
                    if pack[0] == 255 {
                        nat_packet = Some((pack[1], pack[2]));
                        continue;
                    }

                    packages
                        .get_mut(&(pack[0] as usize))
                        .unwrap()
                        .extend_from_slice(&pack[1..]);
                }
            }
        }
    }
}

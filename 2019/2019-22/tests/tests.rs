use std::fs::read_to_string;

use aoc_2019_22::*;
use utility::test_case_n;

test_case_n!(example_new_stack,
"deal into new stack",
    part1: (part1::solve, vec![9,8,7,6,5,4,3,2,1,0], 10, None)
);

test_case_n!(example_deal_3,
"deal with increment 3",
    part1: (part1::solve, vec![0,7,4,1,8,5,2,9,6,3], 10, None)
);
test_case_n!(example_cut,
"cut -4",
    part1: (part1::solve, vec![6,7,8,9,0,1,2,3,4,5], 10, None)
);

test_case_n!(example1,
"deal with increment 7
deal into new stack
deal into new stack",
    part1: (part1::solve, vec![0,3,6,9,2,5,8,1,4,7], 10, None)
);
test_case_n!(example2,
"cut 6
deal with increment 7
deal into new stack",
    part1: (part1::solve, vec![3,0,7,4,1,8,5,2,9,6], 10, None)
);
test_case_n!(example3,
"deal with increment 7
deal with increment 9
cut -2",
    part1: (part1::solve, vec![6,3,0,7,4,1,8,5,2,9], 10, None)
);
test_case_n!(example4,
"deal into new stack
cut -2
deal with increment 7
cut 8
cut -4
deal with increment 7
cut 3
deal with increment 9
deal with increment 3
cut -1",
    part1: (part1::solve, vec![9,2,5,8,1,4,7,0,3,6], 10, None)
);

#[test]
fn test_part2_on_part1_answer() {
    let file = read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt")).unwrap();
    assert_eq!(part2::solve(file, 10007, 1, 2558), 2019)
}

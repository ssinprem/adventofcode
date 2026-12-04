use aoc_2026_02::*;
use utility::test_case_n;

test_case_n!(example1,
"obbvb",
    part1: (part1::solve, 16),
    part2: (part2::solve, 0)
);

test_case_n!(example2,
"roygbv",
    part1: (part1::solve, 11),
    part2: (part2::solve, 0)
);

test_case_n!(example3,
"vbgyor",
    part1: (part1::solve, 30),
    part2: (part2::solve, 0)
);

test_case_n!(example4,
"vvvvvv",
    part1: (part1::solve, 35),
    part2: (part2::solve, 0)
);


use aoc_2026_05::*;
use utility::test_case_n;

test_case_n!(example,
"[9] [*9] [/2] [1->9] [oct] [bksp]",
    part1: (part1::solve, 4268),
    part2: (part2::solve, 35332647)
);

use aoc_2026_01::*;
use utility::test_case_n;

test_case_n!(example,
"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76",
    part1: (part1::solve, 186276),
    part2: (part2::solve, 193050)
);

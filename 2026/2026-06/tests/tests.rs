use aoc_2026_06::*;
use utility::test_case_n;

test_case_n!(example,
"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3",
    part1: (part1::solve, 6),
    part2: (part2::solve, Some((12, 22)), 7, &[(11,20),(10,22),(12,20)])
);

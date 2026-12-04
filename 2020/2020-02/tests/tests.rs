use aoc_2020_02::*;
use utility::test_case_n;

test_case_n!(example,
"1-3 a: abcde
1-3 b: cdefg
2-9 c: ccccccccc",
    part1: (part1::solve, 2),
    part2: (part2::solve, 0)
);

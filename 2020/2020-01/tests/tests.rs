use aoc_2020_01::*;
use utility::test_case_n;

test_case_n!(example,
"1721
979
366
299
675
1456",
    part1: (part1::solve, 1721 * 299),
    part2: (part2::solve, 979 * 366 * 675)
);

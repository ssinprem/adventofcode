use aoc_2019_24::*;
use utility::test_case_n;

test_case_n!(example,
"....#
#..#.
#..##
..#..
#....",
    part1: (part1::solve, 2129920),
    part2: (part2::solve, 99, 10)
);

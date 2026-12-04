use aoc_2026_02::*;
use utility::test_case_n;

test_case_n!(example1, "obbvb", part1: (part1::solve, 16));
test_case_n!(example2, "roygbv", part1: (part1::solve, 11));
test_case_n!(example3, "vbgyor", part1: (part1::solve, 30));
test_case_n!(example4, "vvvvvv", part1: (part1::solve, 35));

test_case_n!(example1, "rybryb", part2: (part2::solve, 32));
test_case_n!(example2, "vrvbvg", part2: (part2::solve, 33));
test_case_n!(example3, "groovyyoyo", part2: (part2::solve, 55));
test_case_n!(example4, "roygbvroygbvroygbv", part2: (part2::solve, 103));

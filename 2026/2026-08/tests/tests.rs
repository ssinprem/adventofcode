use aoc_2026_08::*;
use utility::test_case_n;

test_case_n!(example,
"Seed: abcde
Password start: 60
Password length: 8",
    part1: (part1::solve, "dceacbed".to_string()),
    part2: (part2::solve, "edebcaac".to_string())
);

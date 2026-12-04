use aoc_2026_03::*;
use utility::test_case_n;

test_case_n!(example_1sqaure_1,
"#...#
.....
.....
.....
#...#",
    part1: (part1::solve, 1),
    part2: (part2::solve, 1));

test_case_n!(example_1sqaure_2,
".#..#
.....
.....
.#..#
.....",
    part1: (part1::solve, 1));

test_case_n!(example_1sqaure_3,
".....
.....
.##..
.##..
.....",
    part1: (part1::solve, 1));

test_case_n!(example_1sqaure_4,
"#.###
.##.#
##.##
.#.#.
.##.#",
    part1: (part1::solve, 1));

test_case_n!(example_2sqaure_1,
"#..#
.##.
.##.
#..#",
    part1: (part1::solve, 2));

test_case_n!(example_2sqaure_2,
"#...#
.....
..#.#
.....
#.#.#",
    part1: (part1::solve, 2));

test_case_n!(example_2sqaure_3,
"#...#..
.......
..#...#
.......
#...#..
.......
..#...#",
    part1: (part1::solve, 2));

test_case_n!(example_2sqaure_4,
".##..
.##.#
.....
#.##.
..##.",
    part1: (part1::solve, 2));

test_case_n!(example_5sqaure,
"#.#.#
.....
#.#.#
.....
#.#.#",
    part1: (part1::solve, 5));

test_case_n!(example_30sqaure,
"#####
#####
#####
#####
#####",
    part1: (part1::solve, 30));

test_case_n!(example_1sqaure_2,
".#...
....#
.....
#....
...#.",
    part2: (part2::solve, 1));

test_case_n!(example_1sqaure_3,
"..#..
.....
#...#
.....
..#..",
    part2: (part2::solve, 1));

test_case_n!(example_1sqaure_4,
"....#..
.......
#......
.......
......#
.......
..#....",
    part2: (part2::solve, 1));

test_case_n!(example_6sqaure_1,
"#..#..#
.......
.......
#..#..#
.......
.......
#..#..#",
    part2: (part2::solve, 6));

test_case_n!(example_6sqaure_2,
"..#....
....#..
.#....#
...#...
#....#.
..#....
....#..",
    part2: (part2::solve, 6));

test_case_n!(example_5sqaure,
"#.###
.##.#
##.##
.#.#.
.##.#",
    part2: (part2::solve, 5));

test_case_n!(example_196sqaure,
"#######
#######
#######
#######
#######
#######
#######",
    part2: (part2::solve, 196));


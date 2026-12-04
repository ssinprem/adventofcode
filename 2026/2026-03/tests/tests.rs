use aoc_2026_03::*;
use utility::test_case_n;

test_case_n!(example_1sqaure_1,
"#...#
.....
.....
.....
#...#",
    part1: (part1::solve, 1),
    part2: (part2::solve, 0)
);

test_case_n!(example_1sqaure_2,
".#..#
.....
.....
.#..#
.....",
    part1: (part1::solve, 1),
    part2: (part2::solve, 0)
);

test_case_n!(example_1sqaure_3,
".....
.....
.##..
.##..
.....",
    part1: (part1::solve, 1),
    part2: (part2::solve, 0)
);

test_case_n!(example_1sqaure_4,
"#.###
.##.#
##.##
.#.#.
.##.#",
    part1: (part1::solve, 1),
    part2: (part2::solve, 0)
);

test_case_n!(example_2sqaure_1,
"#..#
.##.
.##.
#..#",
    part1: (part1::solve, 2),
    part2: (part2::solve, 0)
);

test_case_n!(example_2sqaure_2,
"#...#
.....
..#.#
.....
#.#.#",
    part1: (part1::solve, 2),
    part2: (part2::solve, 0)
);

test_case_n!(example_2sqaure_3,
"#...#..
.......
..#...#
.......
#...#..
.......
..#...#",
    part1: (part1::solve, 2),
    part2: (part2::solve, 0)
);

test_case_n!(example_2sqaure_4,
".##..
.##.#
.....
#.##.
..##.",
    part1: (part1::solve, 2),
    part2: (part2::solve, 0)
);

test_case_n!(example_5sqaure,
"#.#.#
.....
#.#.#
.....
#.#.#",
    part1: (part1::solve, 5),
    part2: (part2::solve, 0)
);

test_case_n!(example_30sqaure,
"#####
#####
#####
#####
#####",
    part1: (part1::solve, 30),
    part2: (part2::solve, 0)
);

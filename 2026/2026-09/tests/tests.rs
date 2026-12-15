use aoc_2026_09::*;
use utility::test_case_n;

#[test]
fn test_calculate() {
    let tiny_input = "F-7
|#|
L-J"
    .to_string();
    let tiny_grid = parse(&tiny_input);
    assert_eq!(cal_print_time(&tiny_grid), 50104);

    let large_input = "F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J"
        .to_string();
    let large_grid = parse(&large_input);
    assert_eq!(cal_print_time(&large_grid), 1853455);
}

#[test]
fn test_single_loop() {
    let tiny_input = "F-7
|#|
L-J"
    .to_string();
    let tiny_grid = parse(&tiny_input);
    assert!(is_single_loop(&tiny_grid));
    assert_eq!(find_loop(&tiny_grid), Ok(vec![
        vec![(0, 0), (0, 1), (0, 2), (1, 2), (2, 2), (2, 1), (2, 0), (1, 0)]
    ]));
    let large_input = "F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J"
        .to_string();
    let large_grid = parse(&large_input);
    assert_eq!(find_loop(&large_grid), Err("path in progress".to_string()));
}

test_case_n!(example1,
"...#..
......
F...F.
L..7..
......
...#..",
    part1: (part1::solve, 290521),
    part2: (part2::solve, 662985)
);

test_case_n!(example2,
"..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........",
    part1: (part1::solve, 1853455),
    part2: (part2::solve, 2663193)
);

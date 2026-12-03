use aoc_2019_25::play;
use std::fs::read_to_string;

#[test]
fn manual_play() {
    let file = read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt")).unwrap();
    play(&file);
}

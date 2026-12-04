use aoc_2017_21::*;
use std::error::Error;
use std::fs::read_to_string;

fn main() -> Result<(), Box<dyn Error>> {
    let file = read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt"))?;
    println!(
        "part1 = {}",
        part1::solve(file.clone(), ".#...####".to_string(), 5)
    );
    println!(
        "part2 = {}",
        part1::solve(file.clone(), ".#...####".to_string(), 18)
    );
    Ok(())
}

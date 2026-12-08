use aoc_2026_06::*;
use std::error::Error;
use std::fs::read_to_string;

fn main() -> Result<(), Box<dyn Error>> {
    let file = read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt"))?;
    println!("part1 = {}", part1::solve(file.clone()));
    println!(
        "part2 = {:?}",
        part2::solve(file.clone(), 2026, &[(47, 30), (29, 59), (56, 35)])
    );
    Ok(())
}

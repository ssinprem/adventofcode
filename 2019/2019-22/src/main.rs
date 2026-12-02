use aoc_2019_22::*;
use std::error::Error;
use std::fs::read_to_string;

fn main() -> Result<(), Box<dyn Error>> {
    let file = read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt"))?;
    println!(
        "part1 = {:?}",
        part1::solve(file.clone(), 10007, Some(2019))
    );
    println!(
        "part2 = {:?}",
        part2::solve(file.clone(), 119315717514047, 101741582076661, 2020)
    );
    Ok(())
}

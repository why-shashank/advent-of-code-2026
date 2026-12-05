use std::{
    fs::File,
    io::{self, BufRead, BufReader},
};

fn get_minimum_instructions(barcode: &str) -> usize {
    let bytes = barcode.as_bytes();
    for right in 0..bytes.len() {
        if verify_repetition(right, bytes) {
            return right + 1;
        }
    }
    bytes.len()
}

fn verify_repetition(right: usize, bytes: &[u8]) -> bool {
    let mut string_to_match = bytes[..right + 1].to_vec();
    let length = string_to_match.len();
    for index in right + 1..bytes.len() {
        if string_to_match[index % length] == b'?' {
            string_to_match[index % length] = bytes[index].clone();
        }
        if bytes[index] != string_to_match[index % string_to_match.len()] && bytes[index] != b'?' {
            return false;
        }
    }
    true
}

fn main() -> io::Result<()> {
    let inputs = File::open("input.txt")?;
    let reader = BufReader::new(inputs);
    let mut total = 0;
    let mut combined_input = String::new();
    for line_result in reader.lines() {
        let line = line_result?;
        let trimmed = line.trim();
        if !trimmed.is_empty() {
            total += get_minimum_instructions(trimmed);
            combined_input.extend(trimmed.chars().filter(|c| !c.is_whitespace()));
        }
    }
    println!("Answer to part 1 is {}", total);
    println!(
        "Answer to part 2 is {}",
        get_minimum_instructions(&combined_input)
    );

    Ok(())
}

use std::{collections::HashMap, fs};

fn waypoint_value(b: u8) -> i64 {
    match b {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => panic!("unexpected waypoint: {}", b as char),
    }
}

fn get_steps(mut diff: i64) -> u64 {
    if diff <= 0 {
        diff += 6;
    }
    diff as u64
}

fn get_distance(program: &str) -> u64 {
    let bytes = program.as_bytes();
    let Some(&first) = bytes.first() else {
        return 0;
    };
    let mut total = get_steps(waypoint_value(first));
    for pair in bytes.windows(2) {
        let prev = pair[0];
        let current = pair[1];
        total += get_steps(waypoint_value(current) - waypoint_value(prev));
    }
    total
}

fn rearrange_for_max_distance(program: &str) -> String {
    let mut freq_map = HashMap::new();
    let bytes = program.as_bytes();
    for &c in bytes {
        *freq_map.entry(c).or_insert(0) += 1;
    }
    let mut rearranged_program = String::new();
    for c in [b'r', b'v', b'b', b'g', b'y', b'o'] {
        if freq_map.contains_key(&c) {
            for _ in 0..freq_map[&c] {
                rearranged_program.push(c as char);
            }
        }
    }
    rearranged_program
}

fn main() {
    let input = fs::read_to_string("input.txt").expect("Failed to read input file");
    let input = input.trim();
    let result = get_distance(input);
    println!("Part 1's answer is {}", result);
    let rearranged_program_for_maximum_distance = rearrange_for_max_distance(input);
    let result = get_distance(&rearranged_program_for_maximum_distance);
    println!("Part 2's answer is {}", result);
    // roygbv
}

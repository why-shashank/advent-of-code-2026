use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::collections::HashMap;
use std::fs;

fn get_three_most_common(ids: &[u32]) -> u32 {
    let mut freq_map = HashMap::new();
    for &id in ids {
        *freq_map.entry(id).or_insert(0) += 1;
    }
    let mut max_heap = BinaryHeap::new();
    for (key, value) in freq_map {
        max_heap.push((value, key));
    }
    let first = max_heap.pop().expect("it should not return None");
    let second = max_heap.pop().expect("it should not return None");
    let third = max_heap.pop().expect("it should not return None");
    first.1 * second.1 * third.1
}

fn get_three_least_common(ids: &[u32]) -> u32 {
    let mut freq_map = HashMap::new();
    for &id in ids {
        *freq_map.entry(id).or_insert(0) += 1;
    }
    let mut heap = BinaryHeap::new();
    for (key, value) in freq_map {
        heap.push((Reverse(value), key));
    }
    let first = heap.pop().expect("It should not be None");
    let second = heap.pop().expect("It should not be None");
    let third = heap.pop().expect("It should not be None");
    first.1 * second.1 * third.1
}

fn main() {
    let numbers: Vec<u32> = fs::read_to_string("input.txt")
        .unwrap()
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.parse::<u32>().unwrap())
        .collect();
    println!(
        "Answer to the first part - {}",
        get_three_most_common(&numbers)
    );
    println!(
        "Answer to the second part = {}",
        get_three_least_common(&numbers)
    );
}

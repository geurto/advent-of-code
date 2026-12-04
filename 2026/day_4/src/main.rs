use std::collections::HashSet;
use std::fs::{File, read_to_string};
use std::io::{BufRead, BufReader};

fn check_hashset_size(code: &String, len: usize) -> bool {
    // For each character in c=0..len
    let chars: Vec<char> = code.chars().collect();
    for n in 0..len {
        let mut char_set: HashSet<char> = HashSet::new();
        char_set.insert(chars[n]);

        // Insert all characters at n + k * len into the set
        let mut k: usize = 1;
        while n + k * len < code.len() {
            char_set.insert(chars[n + k * len]);
            k += 1;
        }

        // The set should have only one element, and optionally '?'
        char_set.remove(&'?');
        if char_set.len() > 1 {
            return false;
        }
    }
    true
}

fn find_smallest_pattern(line: &String) -> usize {
    for l in 1..line.len() {
        if check_hashset_size(&line, l) {
            return l;
        }
    }

    line.len()
}

fn part_one(input_file: &str) -> usize {
    let file = File::open(input_file).unwrap();
    let reader = BufReader::new(file);

    let mut total_cost: usize = 0;

    for line in reader.lines() {
        let line = line.unwrap();
        total_cost += find_smallest_pattern(&line);
    }

    total_cost
}

fn part_two(input_file: &str) -> usize {
    let barcode = read_to_string(input_file)
        .unwrap()
        .replace(['\r', '\n'], "");

    find_smallest_pattern(&barcode)
}

fn main() {
    assert_eq!(part_one("data/dummy1"), 16);
    println!("Part one total cost: {}", part_one("data/input"));

    assert_eq!(part_two("data/dummy2"), 16);
    println!("Part two total cost: {}", part_two("data/input"));
}

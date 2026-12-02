use std::collections::HashMap;
use std::fs::read_to_string;

const ORDER: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn get_distance(curr: char, next: char) -> Option<u64> {
    let icurr = ORDER.iter().position(|&c| c == curr)?;
    let mut inext = ORDER.iter().position(|&c| c == next)?;

    if icurr >= inext {
        inext += 6;
    }

    Some((inext - icurr) as u64)
}

fn main() -> std::io::Result<()> {
    let route_raw = read_to_string("data/input")?;
    let route = route_raw.trim_end();

    println!("{}", route);

    let mut occurrence_map: HashMap<char, u64> = HashMap::new();
    occurrence_map.insert('r', 0);
    occurrence_map.insert('o', 0);
    occurrence_map.insert('y', 0);
    occurrence_map.insert('g', 0);
    occurrence_map.insert('b', 0);
    occurrence_map.insert('v', 0);

    let mut total_distance: u64 = 0;
    let mut current_waypoint: char = 'r';

    for c in route.chars() {
        if let Some(dist) = get_distance(current_waypoint, c) {
            total_distance += dist;

            current_waypoint = c;
        }
        let occ = occurrence_map.entry(c).or_insert(0);
        *occ += 1;
    }

    println!("Total distance: {}", total_distance);

    // Part 2
    println!("Occurrences: {:?}", occurrence_map);
    current_waypoint = 'r';
    total_distance = 0;
    for _ in 0..6 {
        // Maximum of 6 steps
        let mut highest_score: u64 = 0;
        let mut new_waypoint: char = 'a';
        let mut occ: u64 = 0;

        for c in ORDER {
            // Check all possible letters
            if let Some(dist) = get_distance(current_waypoint, c)
                && dist > highest_score
                && occurrence_map.get(&c).copied().unwrap_or(0) > 0u64
            {
                highest_score = dist;
                new_waypoint = c;
                occ = occurrence_map.get(&c).copied().unwrap_or(0);
            }
        }
        println!(
            "[Total distance {}] Current waypoint: {}, best candidate: {} (score {}, occ {})",
            total_distance, current_waypoint, new_waypoint, highest_score, occ,
        );
        if occ == 0 {
            continue;
        }
        total_distance += 6 * (occ - 1) + highest_score;
        let new_occ = occurrence_map.entry(new_waypoint).or_insert(0);
        *new_occ = 0;
        current_waypoint = new_waypoint;
    }
    println!("Part 2 total distance: {}", total_distance);

    Ok(())
}

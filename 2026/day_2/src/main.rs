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

    println!("Route: {}", route);

    let mut occurrence_map: HashMap<char, u64> =
        HashMap::from([('r', 0), ('o', 0), ('y', 0), ('g', 0), ('b', 0), ('v', 0)]);

    let mut total_distance: u64 = 0;
    let mut curr: char = 'r';

    for c in route.chars() {
        if let Some(dist) = get_distance(curr, c) {
            total_distance += dist;

            curr = c;
        }
        let occ = occurrence_map.entry(c).or_insert(0);
        *occ += 1;
    }

    println!("Total distance: {}", total_distance);

    // Part 2
    println!("Occurrences: {:?}", occurrence_map);

    // Re-init
    curr = 'r';
    total_distance = 0;

    loop {
        let mut highest_score: u64 = 0;
        let mut next: char = 'a'; // something not in the route
        let mut occ: u64 = 0;

        for c in ORDER {
            // Check all possible destinations
            if let Some(dist) = get_distance(curr, c)
                && dist > highest_score
                && occurrence_map.get(&c).copied().unwrap_or(0) > 0u64
            {
                // if this destination is further, save it
                highest_score = dist;
                next = c;
                occ = occurrence_map.get(&c).copied().unwrap_or(0);
            }
        }
        if occ == 0 {
            break;
        }

        println!(
            "[Total distance {}] Current waypoint: {}, best candidate: {} (score {}, occ {})",
            total_distance, curr, next, highest_score, occ,
        );

        // distance increases by curr->next + (occ - 1) * 6
        total_distance += 6 * (occ - 1) + highest_score;

        // this destination is depleted by curr->next->next->...->next
        let new_occ = occurrence_map.entry(next).or_insert(0);
        *new_occ = 0;

        curr = next;
    }
    println!("Part 2 total distance: {}", total_distance);

    Ok(())
}

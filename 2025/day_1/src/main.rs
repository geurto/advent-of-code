use std::fs::File;
use std::io::{BufRead, BufReader};

fn part_one() -> std::io::Result<usize> {
    let mut num: isize = 50;
    let mut times_at_zero: usize = 0;

    let f = File::open("data/input")?;
    let reader = BufReader::new(f);

    for line in reader.lines() {
        let line = line?;
        if line.is_empty() {
            break;
        }
        let (direction, amount) = line.split_at(1);
        if direction == "L" {
            if let Ok(dn) = str::parse::<isize>(amount) {
                num -= dn;
            } else {
                println!("Error converting amount {amount} to number.");
            }
        } else if direction == "R" {
            if let Ok(dn) = str::parse::<isize>(amount) {
                num += dn;
            } else {
                println!("Error converting amount {amount} to number.");
            }
        } else {
            println!("Invalid direction {direction} (amount {amount})");
        }

        if num % 100 == 0 {
            times_at_zero += 1;
        }
    }
    Ok(times_at_zero)
}

fn part_two() -> std::io::Result<usize> {
    let mut num: isize = 50;
    let mut times_at_zero: usize = 0;

    let f = File::open("data/input")?;
    let reader = BufReader::new(f);

    for line in reader.lines() {
        let line = line?;
        if line.is_empty() {
            break;
        }
        let (direction, amount) = line.split_at(1);
        if direction == "L" {
            if let Ok(dn) = str::parse::<isize>(amount) {
                num -= dn;

                if num == 0 {
                    times_at_zero += 1;
                    continue;
                }

                while num < 0 {
                    num += 100;
                    if num == 0 {
                        times_at_zero += 1;
                        continue;
                    }
                    times_at_zero += 1;
                }
            } else {
                println!("Error converting amount {amount} to number.");
            }
        } else if direction == "R" {
            if let Ok(dn) = str::parse::<isize>(amount) {
                num += dn;

                if num == 0 {
                    times_at_zero += 1;
                    continue;
                }

                while num > 99 {
                    num -= 100;
                    if num == 0 {
                        times_at_zero += 1;
                        continue;
                    }
                    times_at_zero += 1;
                }
            } else {
                println!("Error converting amount {amount} to number.");
            }
        } else {
            println!("Invalid direction {direction} (amount {amount})");
        }
    }

    Ok(times_at_zero)
}

fn main() -> std::io::Result<()> {
    let answer_part_one = part_one()?;
    println!("Answer part one: {answer_part_one}");

    let answer_part_two = part_two()?;
    println!("Answer part two: {answer_part_two}");

    Ok(())
}

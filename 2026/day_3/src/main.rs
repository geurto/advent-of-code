use std::fs::File;
use std::io::{BufRead, BufReader};

struct Forest {
    grid: Vec<Vec<bool>>,
}

impl Forest {
    fn new(input_file: &str) -> std::io::Result<Self> {
        let grid = create_grid(input_file)?;
        Ok(Self { grid })
    }

    fn check_is_square(&self, row: usize, col: usize, size: usize) -> bool {
        // Assume top-left and top-right are already trees
        self.grid[row + size][col] && self.grid[row + size][col + size]
    }

    fn check_is_rotated_square(&self, row: usize, col: usize, dr: usize, dc: usize) -> bool {
        // Again, top-left (0, 0) and top-right (+dr, +dc) are fixed
        // For the third point, it's (+dc, -dr) compared to p2
        // The fourth point is (-dr, -dc) compared to p3
        self.grid[row + dr + dc][col + dc - dr] && self.grid[row + dc][col - dr]
    }

    fn count_squares(&self) -> usize {
        let mut total_squares: usize = 0;

        // Go through each place on the grid
        for (y, row) in self.grid.iter().enumerate() {
            for (x, tree) in row.iter().enumerate() {
                // No tree, no check
                if !tree {
                    continue;
                }
                // Check all other subsequent places in row
                for d in 1..(row.len() - x).min(self.grid.len() - y) {
                    // If a tree is at distance d, run the check
                    if row[x + d] && self.check_is_square(y, x, d) {
                        total_squares += 1;
                    }
                }
            }
        }

        println!("Total squares: {}", total_squares);
        total_squares
    }

    fn count_rotated_squares(&self) -> usize {
        let mut total_squares: usize = 0;

        for (y, row) in self.grid.iter().enumerate() {
            for (x, tree) in row.iter().enumerate() {
                if !tree {
                    continue;
                }

                // Check all subsequent places in grid (bottom-right)
                for dc in 1..(row.len() - x).min(self.grid.len() - y) {
                    for dr in 1..(self.grid.len() - y) {
                        if self.grid[y + dr][x + dc]
                            && y + dr + dc < self.grid.len()
                            && (x as i16) - (dr as i16) >= 0
                            && self.check_is_rotated_square(y, x, dr, dc)
                        {
                            total_squares += 1;
                        }
                    }
                }
            }
        }

        println!("Total squares, allowing rotation: {}", total_squares);
        total_squares
    }
}

fn create_grid(input_file: &str) -> std::io::Result<Vec<Vec<bool>>> {
    let file = File::open(input_file)?;
    let reader = BufReader::new(file);

    let mut grid: Vec<Vec<bool>> = Vec::new();

    println!("----------- Grid:");
    for line in reader.lines() {
        let line = line?;
        println!("{}", line);

        let mut row: Vec<bool> = Vec::new();

        for char in line.chars() {
            if char == '#' {
                row.push(true);
            } else if char == '.' {
                row.push(false);
            } else {
                eprintln!("Invalid char {}", char);
                break;
            }
        }
        grid.push(row);
    }
    Ok(grid)
}

fn part_one(input_file: &str) -> usize {
    let forest: Forest = Forest::new(input_file).unwrap();
    forest.count_squares()
}

fn part_two(input_file: &str) -> usize {
    let forest: Forest = Forest::new(input_file).unwrap();
    forest.count_squares() + forest.count_rotated_squares()
}

fn main() {
    assert_eq!(part_one("data/dummy1_1"), 1);
    assert_eq!(part_one("data/dummy1_2"), 1);
    assert_eq!(part_one("data/dummy1_3"), 2);
    assert_eq!(part_one("data/dummy1_4"), 2);
    assert_eq!(part_one("data/dummy1_5"), 5);
    assert_eq!(part_one("data/dummy1_6"), 30);

    part_one("data/input");

    assert_eq!(part_two("data/dummy2_1"), 1);
    assert_eq!(part_two("data/dummy2_2"), 1);
    assert_eq!(part_two("data/dummy2_3"), 1);
    assert_eq!(part_two("data/dummy2_4"), 6);
    assert_eq!(part_two("data/dummy2_5"), 6);
    assert_eq!(part_two("data/dummy2_6"), 5);
    assert_eq!(part_two("data/dummy2_7"), 196);

    println!("Part 2 number of squares: {}", part_two("data/input"));
}

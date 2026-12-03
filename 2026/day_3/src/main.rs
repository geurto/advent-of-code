use std::fs::File;
use std::io::{BufRead, BufReader};

struct Forest {
    grid: Vec<Vec<bool>>,
    // indices of all trees for more efficient computation
    trees: Vec<(isize, isize)>,
}

impl Forest {
    fn new(input_file: &str) -> std::io::Result<Self> {
        let grid = create_grid(input_file)?;
        let trees = grid
            .iter()
            .enumerate()
            .flat_map(|(r, row)| {
                row.iter()
                    .enumerate()
                    .filter(|&(_, &t)| t)
                    .map(move |(c, _)| (r as isize, c as isize))
            })
            .collect();
        Ok(Self { grid, trees })
    }

    fn is_tree(&self, r: isize, c: isize) -> bool {
        r >= 0
            && c >= 0
            && self
                .grid
                .get(r as usize)
                .and_then(|row| row.get(c as usize))
                .copied()
                .unwrap_or(false)
    }

    fn count_squares(&self, with_rotation: bool) -> usize {
        let mut total_squares: usize = 0;

        // Go through only the trees
        for (i, &(r1, c1)) in self.trees.iter().enumerate() {
            for &(r2, c2) in &self.trees[i + 1..] {
                let (dr, dc) = (r2 - r1, c2 - c1);

                // For normal squares, dr == 0 for the second tree
                if !with_rotation && dr > 0 {
                    break;
                }

                // Check only trees to the right as second tree
                if dc <= 0 {
                    continue;
                }

                // Check third and fourth trees
                if self.is_tree(r1 + dc, c1 - dr) && self.is_tree(r2 + dc, c2 - dr) {
                    total_squares += 1;
                }
            }
        }

        println!("Total squares: {}", total_squares);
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
    Forest::new(input_file).unwrap().count_squares(false)
}

fn part_two(input_file: &str) -> usize {
    Forest::new(input_file).unwrap().count_squares(true)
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

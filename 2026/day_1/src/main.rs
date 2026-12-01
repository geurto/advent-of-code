use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() -> std::io::Result<()> {
    let file = File::open("data/input")?;
    let reader = BufReader::new(file);

    let mut occ: [usize; 1000] = [0; 1000];

    for line in reader.lines() {
        let line = line?;
        let num: usize = line.trim().parse().unwrap();

        occ[num] += 1;
    }

    let mut filtered: Vec<usize> = (0..occ.len()).filter(|&x| occ[x] != 0).collect();
    filtered.sort_by_key(|&x| std::cmp::Reverse(occ[x]));
    println!("Top 3: {:?}", &filtered[..3]);
    let product_highest: usize = filtered[..3].iter().product();

    let last_three: usize = filtered.len() - 3;
    println!("Last three: {:?}", &filtered[last_three..]);
    let product_lowest: usize = filtered[last_three..].iter().product();

    println!(
        "[{last_three} indices] Product highest: {product_highest} | Product lowest: {product_lowest}"
    );
    Ok(())
}

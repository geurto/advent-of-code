use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() -> std::io::Result<()> {
    let file = File::open("data/input")?;
    let reader = BufReader::new(file);

    let mut occ: [u64; 1000] = [0; 1000];

    for line in reader.lines() {
        let line = line?;
        let num: usize = line.trim().parse().unwrap();

        occ[num] += 1;
    }

    let mut indices: Vec<usize> = (0..999).collect();
    indices.sort_by(|&a, &b| occ[b].cmp(&occ[a]));
    let filtered: Vec<usize> = indices
        .into_iter()
        .filter_map(|x| if occ[x] == 0 { None } else { Some(x) })
        .collect();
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

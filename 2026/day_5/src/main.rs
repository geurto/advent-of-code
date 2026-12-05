use std::collections::HashSet;
use std::fs::read_to_string;
use std::str::FromStr;

#[derive(Debug, Clone, PartialEq)]
enum Op {
    Mul(usize),
    Div(usize),
    Append(usize),
    Replace(String, String),
    Oct,
    Backspace,
}

impl FromStr for Op {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let num = |x: &str| {
            x.parse::<usize>()
                .map_err(|e| format!("bad number {x:?}: {e}"))
        };
        if let Some((from, to)) = s.split_once("->") {
            return Ok(Op::Replace(from.to_string(), to.to_string()));
        }
        if let Some(n) = s.strip_prefix('*') {
            return Ok(Op::Mul(num(n)?));
        }
        if let Some(n) = s.strip_prefix('/') {
            return Ok(Op::Div(num(n)?));
        }

        match s {
            "bksp" => Ok(Op::Backspace),
            "oct" => Ok(Op::Oct),
            _ => Ok(Op::Append(num(s)?)),
        }
    }
}

fn parse_ops(input: &str) -> Result<Vec<Op>, String> {
    input
        .split_whitespace()
        .map(|tok| {
            tok.strip_prefix('[')
                .and_then(|t| t.strip_suffix(']'))
                .ok_or_else(|| format!("bad token: {tok}"))?
                .parse()
        })
        .collect()
}

fn apply(m: usize, op: &Op) -> usize {
    match op {
        Op::Mul(n) => multiply(m, *n),
        Op::Div(n) => divide(m, *n),
        Op::Append(n) => append(m, *n),
        Op::Replace(curr, new) => replace(m, curr, new),
        Op::Oct => oct(m),
        Op::Backspace => bksp(m),
    }
}

fn append(m: usize, n: usize) -> usize {
    m * 10 + n
}

fn multiply(m: usize, n: usize) -> usize {
    m * n
}

fn divide(m: usize, n: usize) -> usize {
    (m as f64 / n as f64).floor() as usize
}

fn replace(m: usize, curr: &str, new: &str) -> usize {
    let value_str = m.to_string().replace(curr, new);
    value_str.parse::<usize>().unwrap()
}

fn oct(m: usize) -> usize {
    let value_str = format!("{:o}", m);
    value_str.parse::<usize>().unwrap()
}

fn bksp(m: usize) -> usize {
    let mut value_str = m.to_string();
    let len = value_str.len();
    value_str = value_str[..len - 1].to_string();
    if value_str.is_empty() {
        0
    } else {
        value_str.parse::<usize>().unwrap()
    }
}

fn part_one(input_file: &str) -> usize {
    // Load file
    let ops_str = read_to_string(input_file).unwrap();

    // Gather operations
    let ops = parse_ops(&ops_str).unwrap();

    let mut possible_values: HashSet<usize> = HashSet::from([0]);

    for i in 0..3 {
        let current_values: HashSet<usize> = possible_values.clone();
        for n in current_values {
            for op in &ops {
                possible_values.insert(apply(n, op));
            }
        }
        println!("Possible values after step {}: {:?}", i, possible_values);
    }

    possible_values.iter().sum()
}

fn part_two(input_file: &str) -> usize {
    // Load file
    let ops_str = read_to_string(input_file).unwrap();

    // Gather operations
    let ops = parse_ops(&ops_str).unwrap();

    // Calculate one step and memoize
    let mut possible_values: HashSet<usize> = HashSet::from([0]);
    let mut to_visit: Vec<usize> = vec![0];

    while let Some(n) = to_visit.pop() {
        for op in &ops {
            let m = apply(n, op);
            if m <= 9999 && possible_values.insert(m) {
                to_visit.push(m);
            }
        }
    }
    possible_values.iter().sum()
}

fn main() {
    assert_eq!(part_one("data/dummy"), 4268);
    println!("Part one input result: {}", part_one("data/input"));

    assert_eq!(part_two("data/dummy"), 35332647);
    println!("Part two input result: {}", part_two("data/input"));
}

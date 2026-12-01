use std::collections::HashMap;

pub fn run(input: String) {
    let nums = parse_input(input);

    let mut counts: HashMap<i32, i32> = HashMap::new();

    for num in nums {
        *counts.entry(num).or_insert(0) += 1;
    }

    let mut sorted_counts: Vec<(&i32, &i32)> = counts.iter()
        .collect::<Vec<(&i32, &i32)>>();
    sorted_counts.sort_by(|a, b| a.1.cmp(b.1));

    let p1: i32 = sorted_counts.iter().rev().take(3).map(|(k, _v)| *k).product();
    let p2: i32 = sorted_counts.iter().take(3).map(|(k, _v)| *k).product();

    println!("part 1: {}", p1);
    println!("part 2: {}", p2);
}

fn parse_input(input: String) -> Vec<i32> {
    return input.trim().split('\n')
        .into_iter()
        .map(|n| n.parse::<i32>().unwrap())
        .collect()
}
mod solutions;

use std::collections::HashMap;
use std::env;
use std::fs;

fn main() {
    let solution_map = HashMap::from([
        (String::from("1"), solutions::solution1::run as fn(String)->(i32, i32)),
        (String::from("2"), solutions::solution2::run as fn(String)->(i32, i32)),
    ]);

    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        panic!("need arg for day")
    }

    let day = &args[1];

    let input_file = format!("inputs/{}.txt", day);

    let input = fs::read_to_string(input_file)
        .expect("Unable to read input file");

    if let Some(f) = solution_map.get(day) {
        let out = f(input);
        println!("p1: {}", out.0);
        println!("p2: {}", out.1);
    } else {
        panic!("invalid day")
    }
}

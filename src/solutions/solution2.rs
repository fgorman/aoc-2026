use std::{collections::HashMap};

pub fn run(input: String) -> (i32, i32) {
    let chars = parse_input(input);

    let p1 = get_p1(&chars);
    let p2 = get_p2(&chars);

    return (p1,p2);
}

fn get_p1(input: &Vec<char>) -> i32 {
    let c_to_n = HashMap::from([
        ('r', 0),
        ('o', 1),
        ('y', 2),
        ('g', 3),
        ('b', 4),
        ('v', 5),
    ]);

    let mut curr_pos: i32 = 0;
    let mut out: i32 = 0;
    for c in input {
        let n: i32 = *c_to_n.get(&c).unwrap();
        let steps: i32;
        if n <= curr_pos {
            steps = 6 + n - curr_pos;
        } else {
            steps = n - curr_pos;
        }
        out += steps;
        curr_pos = (curr_pos + steps) % (c_to_n.len()) as i32;
    }

    out
}

fn get_p2(input: &Vec<char>) -> i32 {
    let c_to_n = HashMap::from([
        ('r', 0),
        ('o', 1),
        ('y', 2),
        ('g', 3),
        ('b', 4),
        ('v', 5),
    ]);

    let ranking = HashMap::from([
        ('r', 0),
        ('o', 5),
        ('y', 4),
        ('g', 3),
        ('b', 2),
        ('v', 1),
    ]);

    let mut sorted = input.clone();
    sorted.sort_by(|a, b| ranking.get(a).unwrap().cmp(ranking.get(b).unwrap()));

    let mut curr_pos: i32 = 0;
    let mut out: i32 = 0;
    for c in sorted {
        let n: i32 = *c_to_n.get(&c).unwrap();
        let steps: i32;
        if n <= curr_pos {
            steps = 6 + n - curr_pos;
        } else {
            steps = n - curr_pos;
        }
        out += steps;
        curr_pos = (curr_pos + steps) % (c_to_n.len()) as i32;
    }

    out
}

fn parse_input(input: String) -> Vec<char> {
    return input.trim().chars().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_s2_p1_with_obbvb() {
        let chars = vec!['o', 'b', 'b', 'v', 'b'];
        assert_eq!(get_p1(&chars), 16);
    }

    #[test]
    fn test_s2_p1_with_roygbv() {
        let chars = vec!['r', 'o', 'y', 'g', 'b', 'v'];
        assert_eq!(get_p1(&chars), 11);
    }

    #[test]
    fn test_s2_p1_with_vbgyor() {
        let chars = vec!['v', 'b', 'g', 'y', 'o', 'r'];
        assert_eq!(get_p1(&chars), 30);
    }

    #[test]
    fn test_s2_p1_with_vvvvvv() {
        let chars = vec!['v', 'v', 'v', 'v', 'v', 'v'];
        assert_eq!(get_p1(&chars), 35);
    }

    #[test]
    fn test_s2_p2_with_vrvbvg() {
        let chars = vec!['v', 'r', 'v', 'b', 'v', 'g'];
        assert_eq!(get_p2(&chars), 33);
    }

    #[test]
    fn test_s2_p2_with_groovyyoyo() {
        let chars = vec!['g','r','o','o','v','y','y','o','y','o'];
        assert_eq!(get_p2(&chars), 55);
    }

    #[test]
    fn test_s2_p2_with_roygbvroygbvroygbv() {
        let chars = vec!['r','o','y','g','b','v','r','o','y','g','b','v','r','o','y','g','b','v'];
        assert_eq!(get_p2(&chars), 103);
    }
}
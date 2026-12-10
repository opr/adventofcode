use std::collections::HashMap;
use crate::input_reader::input_reader::read_input_for_day;

pub fn task() {
    let input = read_input_for_day( 2026, 1, false );
    let lines = input.split("\n").map( |l| l.parse::<usize>().unwrap()).collect::<Vec<usize>>();


    let start = std::time::Instant::now();
    let p1 = find_most_frequent(&lines, 3, false).iter().fold( 1, |acc, id| acc * id );
    let end = std::time::Instant::now();

    let p2start = std::time::Instant::now();
    let p2 = find_most_frequent(&lines, 3, true).iter().fold( 1, |acc, id| acc * id );
    let p2end = std::time::Instant::now();

    println!("Part 1: {:?} took {:?}", p1, end-start);
    println!("Part 2: {:?} took {:?}", p2, p2end-p2start);
}

pub fn find_most_frequent( lines: &Vec<usize>, keys_to_find: usize, reverse: bool ) -> Vec::<usize> {
    let mut hashes = HashMap::<usize,usize>::new();
    for line in lines {
        *hashes.entry(*line).or_insert(0) += 1;
    }
    let mut count_vec: Vec<(&usize, &usize)> = hashes.iter().collect();
    count_vec.sort_by(|a, b| b.1.cmp(a.1));
    if reverse {
        count_vec.reverse();
    }
    count_vec.iter().take(keys_to_find).map(|k| k.0.clone()).collect::<Vec<usize>>()
}
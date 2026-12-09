use std::collections::HashMap;
use crate::input_reader::input_reader::read_input_for_day;

pub fn task() {
    let start = std::time::Instant::now();
    let input = read_input_for_day( 2026, 1, false );
    let lines = input.split("\n").map( |l| l.parse::<usize>().unwrap()).collect::<Vec<usize>>();
    let end = std::time::Instant::now();
    println!("Part 1: {:?} took {:?}", find_most_frequent(&lines, 3, false).iter().fold( 1, |acc, id| acc * id ), end-start);
    println!("Part 2: {:?} took {:?}", find_most_frequent(&lines, 3, true).iter().fold( 1, |acc, id| acc * id ), end-start);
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
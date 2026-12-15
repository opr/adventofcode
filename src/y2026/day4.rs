use std::collections::HashSet;
use crate::input_reader::input_reader::read_input_for_day;

pub fn task() {
    let input = read_input_for_day( 2026, 4, false );

    let start = std::time::Instant::now();
    let p1 = task_1(input.clone());
    let end = std::time::Instant::now();

    let p2start = std::time::Instant::now();
    let p2 = task_2(input.clone());
    let p2end = std::time::Instant::now();

    println!("Part 1: {:?} took {:?}", p1, end-start);
    println!("Part 2: {:?} took {:?}", p2, p2end-p2start);
}

pub fn task_1( input: String ) -> usize {
    let mut total_size = 0;
    let lines = input.split("\n").collect::<Vec<&str>>();


    for line in lines {
        let mut line_size = 0;
        let chars = line.chars().collect::<Vec<char>>();
        let mut best_found = false;
        while ! best_found {
            line_size+=1;
            if compare_chunks(&chars, line_size) {
                best_found = true;
                total_size+=line_size;
                continue;
            }
        }
    }
    total_size
}
pub fn task_2( input: String ) -> usize {
    task_1(input.replace("\n", ""))
}

pub fn compare_chunks(input: &Vec::<char>, size: usize) -> bool {
    let chunks = input.chunks(size).collect::<Vec::<&[char]>>();
    for i in 0..size {
        let mut unique_chars = HashSet::<char>::new();
        for chunk in &chunks {
            if i >= chunk.len() || chunk[i]=='?' { continue; }
            unique_chars.insert(chunk[i]);
        }
        if unique_chars.len() > 1 {
            return false;
        }
    }
    true
}
#[cfg(test)]
mod tests {
    use crate::y2026::day4::{compare_chunks, task_1};

    #[test]
    fn test_task_1() {
        assert_eq!(task_1("rrrrrr".to_string()), 1);
        assert_eq!(task_1("rar".to_string()), 2);
        assert_eq!(task_1("rarg".to_string()), 4);
        assert_eq!(task_1("??bg?v??".to_string()), 4);
        assert_eq!(task_1("??bg?v??\nrar".to_string()), 6);
    }

    #[test]
    fn test_compare_chunks() {
        assert_eq!(compare_chunks(&"rr".chars().collect::<Vec<char>>(), 1), true);
        assert_eq!(compare_chunks(&"rar".chars().collect::<Vec<char>>(), 1), false);
        assert_eq!(compare_chunks(&"r?r".chars().collect::<Vec<char>>(), 1), true);
        assert_eq!(compare_chunks(&"rarr?rrar".chars().collect::<Vec<char>>(), 3), true);
        assert_eq!(compare_chunks(&"????b??????".chars().collect::<Vec<char>>(), 1), true);
        assert_eq!(compare_chunks(&"roygbv".chars().collect::<Vec<char>>(), 6), true);
        assert_eq!(compare_chunks(&"roygbv".chars().collect::<Vec<char>>(), 1), false);
        assert_eq!(compare_chunks(&"roygbv".chars().collect::<Vec<char>>(), 2), false);
        assert_eq!(compare_chunks(&"royro".chars().collect::<Vec<char>>(), 3), true);
        assert_eq!(compare_chunks(&"??bg?v??".chars().collect::<Vec<char>>(), 4), true);
        assert_eq!(compare_chunks(&"??bg?v??".chars().collect::<Vec<char>>(), 3), false);
        assert_eq!(compare_chunks(&"??bg?v??".chars().collect::<Vec<char>>(), 2), false);
    }
}
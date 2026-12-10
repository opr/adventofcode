use itertools::Itertools;
use crate::input_reader::input_reader::read_input_for_day;

pub fn task() {
    let input = read_input_for_day( 2026, 2, false );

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

    let instructions = input.chars().map( |l| match l {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("unexpected input char {}", l)
    }).collect::<Vec<usize>>();

    instructions.iter().fold(0, |acc, instruction| acc + find_distance( &(acc%6), instruction, 6))
}
pub fn task_2( input: String ) -> usize {

    let mut instructions = input.chars().map( |l| match l {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("unexpected input char {}", l)
    }).collect::<Vec<usize>>();
    instructions.sort();

    let mut new_program = Vec::<usize>::new();

    let mut curr = 0;
    let mut scanning = true;

    while scanning {
        let count_next_best_instruction = instructions.iter().filter(|v| v == &&curr).count();
        if count_next_best_instruction == 0 {
            curr = (curr+5)%6;
            if curr == 0 {
                scanning = false;
            }
            continue;
        }
        let next_best_instruction_index = instructions.iter().find_position(|f| f == &&curr).unwrap().0;
        new_program.extend(instructions
            .drain(next_best_instruction_index..next_best_instruction_index + count_next_best_instruction)
        );

        curr = (curr+5)%6;
        if curr == 0 {
            scanning = false;
        }
    }
    new_program.iter().fold(0, |acc, instruction| acc + find_distance( &(acc%6), instruction, 6))
}

pub fn find_distance( curr: &usize, next: &usize, len: usize ) -> usize {
    if curr == next {
        return len
    }

    if curr < next {
        return next - curr;
    }

    (len-curr)+next
}

#[cfg(test)]
mod tests {
    use crate::y2026::day2::task_1;
    use crate::y2026::day2::task_2;
    use crate::y2026::day2::find_distance;

    #[test]
    fn test_find_distance () {
        assert_eq!( find_distance( &0, &1, 6 ), 1 );
        assert_eq!( find_distance( &0, &0, 6 ), 6 );
        assert_eq!( find_distance( &5, &3, 6 ), 4 );
    }

    #[test]
    fn test_task_1() {
        assert_eq!(task_1("roygbv".to_string()), 11);
        assert_eq!(task_1("vbgyor".to_string()), 30);
        assert_eq!(task_1("vvvvvv".to_string()), 35);
    }

    #[test]
    fn test_task_2() {
        assert_eq!(task_2("vrvbvg".to_string()), 33);
        assert_eq!(task_2("groovyyoyo".to_string()), 55);
        assert_eq!(task_2("roygbvroygbvroygbv".to_string()), 103);
    }
}
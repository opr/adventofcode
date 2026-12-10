use crate::input_reader::input_reader::read_input_for_day;

pub fn task() {
    let input = read_input_for_day( 2026, 2, false );

    let start = std::time::Instant::now();
    let p1 = task_1(input);
    let end = std::time::Instant::now();

    println!("Part 1: {:?} took {:?}", p1, end-start);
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
}
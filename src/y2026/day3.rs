use std::collections::HashSet;
use itertools::Itertools;
use pathfinding::num_traits::{abs, ToPrimitive};
use crate::updated_grid_utils::updated_grid_utils::{Grid, Cell};
use crate::input_reader::input_reader::read_input_for_day;

pub fn task() {
    let input = read_input_for_day( 2026, 3, false );

    let start = std::time::Instant::now();
    let p1 = task_1(input.clone());
    let end = std::time::Instant::now();

    let p2start = std::time::Instant::now();
    let p2 = task_2(input.clone());
    let p2end = std::time::Instant::now();

    println!("Part 1: {:?} took {:?}", p1, end-start);
    println!("Part 2: {:?} took {:?}", p2, p2end-p2start);
}

#[derive(Clone, Debug, Copy)]
struct TreePlot {
    has_tree: bool,
}

fn prepare_grid( input: String ) -> Grid<TreePlot> {
    let rows: Vec<String> = input.split("\n").map(|r| r.to_string() ).collect::<Vec<String>>();
    let mut squares: Vec<Cell<TreePlot>> = Vec::new();
    let mut y = 0;

    for row in &rows {
        let mut x = 0;
        for sq in row.chars() {
            squares.push( Cell {
                features: TreePlot{ has_tree: sq == '#' },
                x,
                y,
            } );
            x+=1;
        }
        y += 1;
    }
    Grid {
        height: rows.len(),
        width: rows[0].len(),
        members: squares
    }
}

pub fn task_1( input: String ) -> usize {
    let grid = prepare_grid( input );
    grid.members.iter().filter(|p|p.features.has_tree).fold( 0, | acc, cell | {
        let distances = grid.members.iter().filter(|c| c.y == cell.y && c.x > cell.x && c.features.has_tree).map(|found_cell| found_cell.x - cell.x).collect::<Vec<usize>>();
        if distances.len() == 0 {
            return acc;
        }
        let mut sub_acc = 0;
        for distance in distances {
            match grid.cell_at_xy_has(cell.x, cell.y + distance, |p| p.has_tree) && grid.cell_at_xy_has(cell.x + distance, cell.y + distance, |p| p.has_tree) {
                false => sub_acc+=0,
                true => sub_acc+=1
            }
        }
        sub_acc + acc
    })
}
pub fn task_2( input: String ) -> usize {
    let grid = prepare_grid( input );
    struct LShape {
        y: isize,
        x: isize
    }
    let mut found_squares = HashSet::<Vec<(usize,usize)>>::new();
    grid.members.iter().filter(|p|p.features.has_tree).fold( 0, | acc, cell | {
        let distances = grid.members.iter()
            .filter(|c| c.x > cell.x && c.features.has_tree)
            .map(|found_cell| LShape{ x: found_cell.x.to_isize().unwrap() - cell.x.to_isize().unwrap(), y: found_cell.y.to_isize().unwrap() - cell.y.to_isize().unwrap(), } )
            .collect::<Vec<LShape>>();

        if distances.len() == 0 {
            return acc;
        }
        let mut sub_acc = 0;
        for shape in distances {
            let top_right_x = cell.x.checked_add_signed(shape.x).unwrap();
            let top_right_y = cell.y.checked_add_signed(shape.y).unwrap();
            let clockwise = shape.y > 0;
            // Bottom left = current X + L shape X, current Y + L shape Y
            let bottom_left_x = match clockwise {
                true => match cell.x.checked_sub_signed(shape.y) {
                    Some(x) => x,
                    None => {
                        continue;
                    }
                }
                false => match cell.x.checked_add_signed(shape.y) {
                    Some(x) => x,
                    None => {
                        continue;
                    }
                }
            };
            let bottom_left_y = match cell.y.checked_add_signed(shape.x) {
                Some(y) => y as usize,
                None => {
                    continue;
                }
            };
            // Bottom right = current X + L shape X + L shape Y, current Y + L shape Y
            let bottom_right_x = match clockwise {
                true => match cell.x.checked_add_signed(shape.x) {
                    Some(x) => x.checked_sub_signed(shape.y).unwrap(),
                    None => {
                        continue;
                    }
                }
                false => match cell.x.checked_add_signed(shape.y) {
                    Some(x) => x.checked_add_signed(shape.x).unwrap(),
                    None => {
                        continue;
                    }
                }
            };
            let bottom_right_y = match cell.y.checked_add_signed(shape.x+shape.y) {
                Some(y) => y as usize,
                None => {
                    continue;
                }
            };

            let mut square_vec = Vec::<(usize,usize)>::new();
            square_vec.push((bottom_left_x,bottom_left_y));
            square_vec.push((bottom_right_x,bottom_right_y));
            square_vec.push((top_right_x,top_right_y));
            square_vec.push((cell.x,cell.y));
            square_vec.sort();

            let mut diffs: Vec<usize> = square_vec.iter().tuple_combinations().map(|((x1,y1),(x2,y2)) | (x1.abs_diff(*x2) * x1.abs_diff(*x2)) + (y1.abs_diff(*y2)*y1.abs_diff(*y2)) ).collect::<Vec<usize>>();
            diffs.sort();

            let d = diffs.get(0).unwrap();
            let is_square = diffs.iter().take(4).all(|f| f==d) && diffs.iter().skip(4).take(2).all(|f|*f==d*2);


            match is_square && grid.cell_at_xy_has(bottom_left_x, bottom_left_y, |p| p.has_tree) &&
                grid.cell_at_xy_has(bottom_right_x, bottom_right_y, |p| p.has_tree) &&
                found_squares.insert(square_vec.clone()){
                true => {
                    sub_acc+=1;

                },
                _ => ()
            };
        }
        sub_acc + acc
    })
}

#[cfg(test)]
mod tests {
    use crate::y2026::day3::{task_1, task_2};

    #[test]
    fn test_task_1() {
        assert_eq!(task_1("#...#\n.....\n.....\n.....\n#...#".to_string()), 1);
        assert_eq!(task_1(".#..#\n.....\n.....\n.#..#\n.....".to_string()), 1);
        assert_eq!(task_1("#.###\n.##.#\n##.##\n.#.#.\n.##.#".to_string()), 1);
        assert_eq!(task_1("#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#".to_string()), 2);
        assert_eq!(task_1("#####\n#####\n#####\n#####\n#####".to_string()), 30);
    }

    #[test]
    fn test_task_2_one() {
        assert_eq!(task_2("#...#\n.....\n.....\n.....\n#...#".to_string()), 1);
        assert_eq!(task_2(".#...\n....#\n.....\n#....\n...#.".to_string()), 1);
        assert_eq!(task_2("..#..\n.....\n#...#\n.....\n..#..".to_string()), 1);
        assert_eq!(task_2("....#..\n.......\n#......\n.......\n......#\n.......\n..#....".to_string()), 1);
    }
    #[test]
    fn test_task_2_six() {
        assert_eq!(task_2("#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#".to_string()), 6);
        assert_eq!(task_2("..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..".to_string()), 6);
    }
    #[test]
    fn test_task_2_five() {
        assert_eq!(task_2("#.###\n.##.#\n##.##\n.#.#.\n.##.#".to_string()), 5);
    }
    #[test]
    fn test_task_2_196() {
        assert_eq!(task_2("#######\n#######\n#######\n#######\n#######\n#######\n#######".to_string()), 196);
    }
}
use crate::updated_grid_utils::updated_grid_utils::{Grid,Cell};
use crate::input_reader::input_reader::read_input_for_day;

pub fn task() {
    let input = read_input_for_day( 2026, 3, false );

    let start = std::time::Instant::now();
    let p1 = task_1(input.clone());
    let end = std::time::Instant::now();

    println!("Part 1: {:?} took {:?}", p1, end-start);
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

#[cfg(test)]
mod tests {
    use crate::y2026::day3::task_1;

    #[test]
    fn test_task_1() {
        assert_eq!(task_1("#...#\n.....\n.....\n.....\n#...#".to_string()), 1);
        assert_eq!(task_1(".#..#\n.....\n.....\n.#..#\n.....".to_string()), 1);
        assert_eq!(task_1("#.###\n.##.#\n##.##\n.#.#.\n.##.#".to_string()), 1);
        assert_eq!(task_1("#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#".to_string()), 2);
        assert_eq!(task_1("#####\n#####\n#####\n#####\n#####".to_string()), 30);
    }
}
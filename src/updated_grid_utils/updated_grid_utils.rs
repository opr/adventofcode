#[derive(Debug)]
pub struct Grid<T: Copy> {
    pub height: usize,
    pub width: usize,
    pub members: Vec<Cell<T>>,
}

impl<T: Copy> Grid<T> {
    pub fn get(&self, x: usize, y: usize) -> Option<&Cell<T>>{
        self.members.iter().find(|p| p.x == x && p.y == y)
    }

    pub fn cell_at_xy_has(&self, x:usize, y:usize, mut predicate: impl FnMut(T) -> bool) -> bool {
        let cell = self.get(x,y);
        match cell {
            None => {
                false
            },
            Some(..) => {
                predicate(cell.unwrap().features)
            }
        }
    }
}

#[derive(PartialEq, Debug)]
pub struct Cell<T: Copy> {
    pub x: usize,
    pub y: usize,
    pub features: T
}


#[cfg(test)]
mod tests {
    use crate::updated_grid_utils::updated_grid_utils::{Cell, Grid};

    #[test]
    fn test_grid_struct_get() {
        #[derive(Copy, Clone, PartialEq, Debug)]
        struct CustomCellFeatures {
            is_big: bool,
            bigness: usize
        }
        let mut cells = vec![];
        for y in 0..10 {
            for x in 0..10 {
                cells.push(Cell {
                    x,y,
                    features: CustomCellFeatures {
                        is_big: x*y>50,
                        bigness: x*y
                    },
                })
            }
        }
        let g = Grid {
            height: 2,
            width: 2,
            members: cells
        };
        assert_eq!( g.get(9,9).unwrap().features.bigness, 81);
        assert_eq!( g.get(9,9).unwrap().features.is_big, true);
        assert_eq!( g.get(100,100), None );
    }

    #[test]
    fn test_grid_struct_cell_at_xy_has() {
        #[derive(Copy, Clone, PartialEq, Debug)]
        struct CustomCellFeatures {
            is_big: bool,
            bigness: usize
        }
        let mut cells = vec![];
        for y in 0..10 {
            for x in 0..10 {
                cells.push(Cell {
                    x,y,
                    features: CustomCellFeatures {
                        is_big: x*y>50,
                        bigness: x*y
                    },
                })
            }
        }
        let g = Grid {
            height: 2,
            width: 2,
            members: cells
        };
        assert_eq!( g.cell_at_xy_has(9,9, |f| f.is_big), true);
        assert_eq!( g.cell_at_xy_has(3,7, |f| f.bigness == 21), true);
        assert_eq!( g.cell_at_xy_has(5,7, |f| f.bigness == 55), false);
        assert_eq!( g.cell_at_xy_has(5,903, |f| f.bigness == 55), false);
    }
}
use crate::utils::grid::{Dir, Grid};

pub struct Puzzle {
    nb_step:usize,
    grid:Grid,
    start:(usize,usize)
}

impl Puzzle {
    pub fn set_nb_step(&mut self, nb_step:usize) {
        self.nb_step = nb_step;
    }
}
pub fn parse(input:String) -> Puzzle {
    let mut start:(usize,usize) = (0,0);
    for (start_y, l) in input.lines().enumerate() {
        if let Some(start_x) = l.find('S')  {
            start = (start_x,start_y);
        }
    }
    let grid = Grid::build(input);
    let nb_step = 64;
    Puzzle{nb_step, grid, start}
}

const NB_CELL:usize = 131 * 131;

pub fn part1(puzzle:&Puzzle) -> String {
    let (w,h) = puzzle.grid.size();
    let nb_cell = w*h;
    assert_eq!(nb_cell, NB_CELL);
    let mut reached:[bool;NB_CELL] = [false; NB_CELL];
    reached[puzzle.start.0 + puzzle.start.1 * w] = true;
    let mut reachable:[bool;NB_CELL] = [false; NB_CELL];
    for _ in 0..puzzle.nb_step {
        for x in 0..w {
            for y in 0..h {
                if reached[w*x+y] {
                    for d in Dir::all() {
                        if let Ok(new_pos) = d.get_next((x,y), (w,h)) {
                            let c = puzzle.grid.get(new_pos).unwrap();
                            if c == b'.' || c == b'S' {
                                reachable[new_pos.0+new_pos.1*w] = true;
                            }
                        }
                    }
                }
            }
        }
        reached = reachable;
        reachable = [false; NB_CELL];
    }
    reached.iter().filter(|v| **v).count().to_string()
}

pub fn part2(_:&Puzzle) -> String {
    // TODO : find a soltion without simulating all the steps, using diamond pattern and symetry
    // reachable cells are in a diamond pattern, and the pattern is the same every 4 steps, so we can compute the number of reachable cells at step 0,1,2,3 and then multiply by the number of cycles
    "2".to_string()
}
use crate::utils::grid::Grid;

pub fn parse(input:String) -> Grid {
        Grid::build(input)
}

fn is_square(g:&Grid, (x,y):(usize,usize),(ux,uy):(usize,usize)) -> bool {
    if g.get((x+ux,y+uy)).unwrap_or(0) != b'#' {
        return false;
    }
    if g.get((x-uy,y+ux)).unwrap_or(0) != b'#' {
        return false;
    }
    if g.get((x+ux-uy,y+uy+ux)).unwrap_or(0) != b'#' {
        return false;
    }
    return true;
}

pub fn part1(grid:&Grid) -> String {
    let mut nb_squares = 0;
    for x in 0..grid.width() {
        for y in 0..grid.height() {
            if grid.get((x,y)).unwrap() != b'#' {
                continue;
            }
            for l in 1..(grid.width()-x).min(grid.height()-y) {
                if is_square(&grid, (x,y),(l,0)) {
                    nb_squares += 1;
                }
            }
        }
    }

    nb_squares.to_string()
}

pub fn part2(grid:&Grid) -> String {
    
    let mut nb_squares = 0;
    
    for x in 0..grid.width() {
        for y in 0..grid.height() {
            // first optimization if first point is not a # continue
            if grid.get((x,y)).unwrap() != b'#' {
                continue;
            }
            for ux in 1..(grid.width()-x) {
                for uy in 0..(grid.height() - y).min(x+1) {
                    if is_square(&grid, (x,y),(ux,uy)) {
                        nb_squares += 1;
                    }
                }
            }
        }
    }
    nb_squares.to_string()
}

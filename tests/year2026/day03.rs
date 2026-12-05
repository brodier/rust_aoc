use aoc::year2026::day03::*;

const TEST1: &str = "\
#...#
.....
.....
.....
#...#
";
const TEST2: &str = "\
.#..#
.....
.....
.#..#
.....
";
const TEST3: &str = "\
.....
.....
.##..
.##..
.....
";
const TEST4: &str = "\
#.###
.##.#
##.##
.#.#.
.##.#
";
const TEST5: &str = "\
#..#
.##.
.##.
#..#
";
const TEST6: &str = "\
#...#
.....
..#.#
.....
#.#.#
";

const TEST7: &str = "\
#...#..
.......
..#...#
.......
#...#..
.......
..#...#
";

const TEST8: &str = "\
.##..
.##.#
.....
#.##.
..##.
";

const TEST9: &str = "\
#.#.#
.....
#.#.#
.....
#.#.#
";

const TEST10: &str = "\
#####
#####
#####
#####
#####
";

const TEST11: &str = "\
.#...
....#
.....
#....
...#.";

const TEST12: &str = "\
..#..
.....
#...#
.....
..#..
";

const TEST13: &str = "\
....#..
.......
#......
.......
......#
.......
..#....
";



#[test]
fn part1_ex1_test() {
    let v = parse(TEST1.to_string());
    assert_eq!(part1(&v), "1");
}

#[test]
fn part1_ex2_test() {
    let v = parse(TEST2.to_string());
    assert_eq!(part1(&v), "1");
}

#[test]
fn part1_ex3_test() {
    let v = parse(TEST3.to_string());
    assert_eq!(part1(&v), "1");
}

#[test]
fn part1_ex4_test() {
    let v = parse(TEST4.to_string());
    assert_eq!(part1(&v), "1");
}

#[test]
fn part1_ex5_test() {
    let v = parse(TEST5.to_string());
    assert_eq!(part1(&v), "2");
}

#[test]
fn part1_ex6_test() {
    let v = parse(TEST6.to_string());
    assert_eq!(part1(&v), "2");
}

#[test]
fn part1_ex7_test() {
    let v = parse(TEST7.to_string());
    assert_eq!(part1(&v), "2");
}

#[test]
fn part1_ex8_test() {
    let v = parse(TEST8.to_string());
    assert_eq!(part1(&v), "2");
}

#[test]
fn part1_ex9_test() {
    let v = parse(TEST9.to_string());
    assert_eq!(part1(&v), "5");
}

#[test]
fn part1_ex10_test() {
    let v = parse(TEST10.to_string());
    assert_eq!(part1(&v), "30");
}

#[test]
fn part2_ex1_test() {
    let v = parse(TEST1.to_string());
    assert_eq!(part2(&v), "1");
}

#[test]
fn part2_ex2_test() {
    let v = parse(TEST11.to_string());
    assert_eq!(part2(&v), "1");
}

#[test]
fn part2_ex3_test() {
    let v = parse(TEST12.to_string());
    assert_eq!(part2(&v), "1");
}


#[test]
fn part2_ex4_test() {
    let v = parse(TEST13.to_string());
    assert_eq!(part2(&v), "1");
}
use aoc::year2026::day02::*;

const TEST1: &str = "obbvb";
const TEST2: &str = "roygbv";
const TEST3: &str = "vbgyor";
const TEST4: &str = "vvvvvv";
const TEST5: &str = "rybryb";

#[test]
fn part1_ex1_test() {
    let v = parse(TEST1.to_string());
    assert_eq!(part1(&v), "16");
}

#[test]
fn part1_ex2_test() {
    let v = parse(TEST2.to_string());
    assert_eq!(part1(&v), "11");
}

#[test]
fn part1_ex3_test() {
    let v = parse(TEST3.to_string());
    assert_eq!(part1(&v), "30");
}

#[test]
fn part1_ex4_test() {
    let v = parse(TEST4.to_string());
    assert_eq!(part1(&v), "35");
}

#[test]
fn part2_test() {
    let v = parse(TEST5.to_string());
    assert_eq!(part2(&v), "32");
}
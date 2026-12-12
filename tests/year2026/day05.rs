use aoc::year2026::day05::*;

const EXAMPLE: &str = "\
";

#[test]
fn part1_test() {
    let v = parse(EXAMPLE.to_string());
    assert_eq!(part1(&v), "1");
}

#[test]
fn part2_test() {
    let v = parse(EXAMPLE.to_string());
    assert_eq!(part2(&v), "2");
}
use aoc::year2026::day06::*;

const EXAMPLE: &str = "\
[9] [*9] [/2] [1->9] [oct] [bksp]
";

#[test]
fn part1_test() {
    let v = parse(EXAMPLE.to_string());
    assert_eq!(part1(&v), "4268");
}

#[test]
fn part2_test() {
    let v = parse(EXAMPLE.to_string());
    assert_eq!(part2(&v), "35332647");
}
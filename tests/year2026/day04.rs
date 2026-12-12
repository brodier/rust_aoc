use aoc::year2026::day04::*;

const EXAMPLE: &str = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";

#[test]
fn part1_test() {
    let v = parse(EXAMPLE.to_string());
    assert_eq!(part1(&v), "16");
}

#[test]
fn part2_test() {
    let v = parse(EXAMPLE.to_string());
    assert_eq!(part2(&v), "2");
}
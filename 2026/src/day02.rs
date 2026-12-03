use std::collections::HashMap;

#[aoc(day2, part1)]
pub fn part1(input: &str) -> usize {
    let order = ['r', 'o', 'y', 'g', 'b', 'v'];
    let map: HashMap<_, _> = order.into_iter().enumerate().map(|(a, b)| (b, a)).collect();
    let mut pos = 0;
    for c in input.chars() {
        let mut next = map[&c];
        if next <= (pos % 6) {
            next += 6;
        }
        pos += next - (pos % 6);
    }
    pos
}

#[aoc(day2, part2)]
pub fn part2(input: &str) -> usize {
    let order = ['r', 'o', 'y', 'g', 'b', 'v'];
    let map: HashMap<_, _> = order.into_iter().enumerate().map(|(a, b)| (b, a)).collect();
    let mut counter = [0; 6];
    for c in input.chars() {
        let i = map[&c];
        counter[i] += 1;
    }
    let new_program = "r".repeat(counter[0])
        + &"v".repeat(counter[5])
        + &"b".repeat(counter[4])
        + &"g".repeat(counter[3])
        + &"y".repeat(counter[2])
        + &"o".repeat(counter[1]);
    part1(&new_program)
}

#[test]
fn part1_test() {
    let input = "obbvb";
    assert_eq!(part1(input), 16);
}

#[test]
fn part2_test() {
    assert_eq!(part2("rybryb"), 32);
    assert_eq!(part2("vrvbvg"), 33);
}

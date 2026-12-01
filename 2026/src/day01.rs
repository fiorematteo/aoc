#[aoc(day1, part1)]
pub fn part1(input: &str) -> usize {
    let mut counter = [0; 1000];
    for n in input.lines().map(|l| l.parse::<usize>().unwrap()) {
        counter[n] += 1;
    }
    let mut counter: Vec<_> = counter
        .into_iter()
        .enumerate()
        .map(|(a, b)| (-b, a))
        .collect();
    counter.sort();
    counter[0].1 * counter[1].1 * counter[2].1
}

#[aoc(day1, part2)]
pub fn part2(input: &str) -> usize {
    let mut counter = [0; 1000];
    for n in input.lines().map(|l| l.parse::<usize>().unwrap()) {
        counter[n] += 1;
    }
    let mut counter: Vec<_> = counter
        .into_iter()
        .enumerate()
        .filter(|(_, x)| *x != 0)
        .map(|(a, b)| (b, a))
        .collect();
    counter.sort();
    counter[0].1 * counter[1].1 * counter[2].1
}

#[test]
fn part1_test() {
    let input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
    assert_eq!(part1(input), 186276);
}

#[test]
fn part2_test() {
    let input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
    assert_eq!(part2(input), 193050);
}

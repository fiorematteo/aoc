#[aoc(day8, part1)]
pub fn part1(input: &str) -> String {
    let mut lines = input.lines().map(|l| l.split_once(": ").unwrap().1);
    let mut seed = lines.next().unwrap().to_string();
    let start: usize = lines.next().unwrap().parse().unwrap();
    let length: usize = lines.next().unwrap().parse().unwrap();

    for n in 1.. {
        let copy: String = seed[n - 1..n + n - 1].chars().rev().collect();
        seed.push_str(&copy);
        if seed.len() >= start + length {
            return seed[start - 1..start + length - 1].to_string();
        }
    }
    unreachable!()
}

#[aoc(day8, part2)]
pub fn part2(input: &str) -> String {
    let mut lines = input.lines().map(|l| l.split_once(": ").unwrap().1);
    let seed = lines.next().unwrap().to_string();
    let start: usize = lines.next().unwrap().parse::<usize>().unwrap() - 1;
    let length: usize = lines.next().unwrap().parse().unwrap();

    let start = start + 100000000000000;
    (0..length).map(|i| solve(&seed, start + i)).collect()
}

fn solve(seed: &str, index: usize) -> char {
    if index < seed.len() {
        return seed.chars().nth(index).unwrap();
    }

    let extenstion_index = index - seed.len();

    let step = ((8 * extenstion_index + 1).isqrt() - 1) / 2;
    let from_end = step * (step + 1) / 2 - extenstion_index;
    let previous_index = 2 * step + from_end;

    solve(seed, previous_index)
}

#[test]
fn part1_test() {
    let input = "Seed: abcde
Password start: 60
Password length: 8";
    assert_eq!(part1(input), "dceacbed");
}

#[test]
fn part2_test() {
    let input = "Seed: abcde
Password start: 60
Password length: 8";
    assert_eq!(part2(input), "dceacbed");
}

use std::collections::VecDeque;

#[aoc(day4, part1)]
pub fn part1(input: &str) -> usize {
    let mut total = 0;
    for line in input.lines() {
        let line: Vec<_> = line.chars().collect();
        let colors = ['r', 'o', 'y', 'g', 'b', 'v'];
        let mut queue: VecDeque<_> = vec![vec![]].into();
        while let Some(prev) = queue.pop_front() {
            let mut stop = false;
            for col in colors {
                let mut pattern = prev.to_vec();
                pattern.push(col);
                if matches(&line, &pattern) {
                    stop = true;
                    total += pattern.len();
                    break;
                } else {
                    queue.push_back(pattern);
                }
            }
            if stop {
                break;
            }
        }
    }
    total
}

#[aoc(day4, part2)]
pub fn part2(input: &str) -> usize {
    let input: Vec<_> = input.lines().flat_map(|l| l.chars()).collect();
    for size in 1..input.len() / 2 {
        let mut found_solution = true;
        let mut solution = vec![None; size];
        for i in 0..input.len() {
            if input[i] == '?' {
                continue;
            }
            if let Some(s) = solution[i % size] {
                if s != input[i] {
                    found_solution = false;
                    break;
                }
            }
            solution[i % size] = Some(input[i]);
        }
        if found_solution {
            return size;
        }
    }
    0
}

pub fn matches(input: &[char], pattern: &[char]) -> bool {
    if pattern.len() == 0 {
        return false;
    }
    for (i, &c) in input.iter().enumerate() {
        if c != '?' && pattern[i % pattern.len()] != c {
            return false;
        }
    }
    true
}

#[test]
fn part1_test() {
    let input = "o??v???y";
    assert_eq!(part1(input), 5);
}

#[test]
fn part2_test() {
    let input = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";
    assert_eq!(part2(input), 16);
}

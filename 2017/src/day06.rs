use std::{cmp::Reverse, collections::HashSet};

#[aoc(day6, part1)]
pub fn part1(input: &str) -> usize {
    let mut banks: Vec<usize> = input
        .split_whitespace()
        .map(str::parse)
        .collect::<Result<_, _>>()
        .unwrap();
    println!("{:?}", banks);
    let mut seen = HashSet::new();
    seen.insert(banks.clone());
    for cycles in 1.. {
        let (_, Reverse(max_i)) = banks
            .iter()
            .enumerate()
            .map(|(a, b)| (b, Reverse(a)))
            .max()
            .unwrap();
        let blocks = banks[max_i];
        banks[max_i] = 0;
        for i in 1..blocks + 1 {
            let ii = (max_i + i) % banks.len();
            banks[ii] += 1;
        }

        println!("{:?}", banks);
        if !seen.insert(banks.clone()) {
            return cycles;
        }
    }
    unreachable!()
}

#[aoc(day6, part2)]
pub fn part2(input: &str) -> usize {
    let mut banks: Vec<usize> = input
        .split_whitespace()
        .map(str::parse)
        .collect::<Result<_, _>>()
        .unwrap();
    println!("{:?}", banks);
    let mut seen = HashSet::new();
    seen.insert(banks.clone());
    let mut first_cycle = 0;
    let mut repeated_state = None;
    for cycle in 1.. {
        let (_, Reverse(max_i)) = banks
            .iter()
            .enumerate()
            .map(|(a, b)| (b, Reverse(a)))
            .max()
            .unwrap();
        let blocks = banks[max_i];
        banks[max_i] = 0;
        for i in 1..blocks + 1 {
            let ii = (max_i + i) % banks.len();
            banks[ii] += 1;
        }

        if let Some(repeated_state) = &repeated_state {
            if *repeated_state == banks {
                return cycle - first_cycle;
            }
        }

        println!("{:?}", banks);
        if !seen.insert(banks.clone()) {
            if first_cycle == 0 {
                first_cycle = cycle;
                repeated_state = Some(banks.clone());
            }
        }
    }
    unreachable!()
}

#[cfg(test)]
mod tests {
    #[test]
    fn part1() {
        let input = "0 2 7 0";
        assert_eq!(super::part1(input), 5);
    }

    #[test]
    fn part2() {
        let input = "0 2 7 0";
        assert_eq!(super::part2(input), 4);
    }
}

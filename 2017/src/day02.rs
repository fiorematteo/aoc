use itertools::{Itertools, MinMaxResult};

#[aoc(day2, part1)]
pub fn part1(input: &str) -> u32 {
    input
        .lines()
        .map(|line| {
            match line
                .split_whitespace()
                .map(|n| n.parse::<u32>().unwrap())
                .minmax()
            {
                MinMaxResult::MinMax(min, max) => min.abs_diff(max),
                _ => unreachable!(),
            }
        })
        .sum()
}

#[aoc(day2, part2)]
pub fn part2(input: &str) -> u32 {
    input
        .lines()
        .map(|line| {
            let nums: Vec<_> = line
                .split_whitespace()
                .map(|n| n.parse::<u32>().unwrap())
                .collect();
            for i in 0..nums.len() {
                for j in i + 1..nums.len() {
                    if nums[i] % nums[j] == 0 {
                        return nums[i] / nums[j];
                    } else if nums[j] % nums[i] == 0 {
                        return nums[j] / nums[i];
                    }
                }
            }
            unreachable!()
        })
        .sum()
}

#[cfg(test)]
mod tests {
    #[test]
    fn part2() {
        let input = "5 9 2 8
9 4 7 3
3 8 6 5";
        assert_eq!(super::part2(input), 9);
    }
}

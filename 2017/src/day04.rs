use std::collections::HashSet;

#[aoc(day4, part1)]
pub fn part1(input: &str) -> usize {
    input
        .lines()
        .map(|line| {
            let words: Vec<_> = line.split_whitespace().collect();
            let words_count = words.len();
            let words_set: HashSet<_> = words.into_iter().collect();
            words_count == words_set.len()
        })
        .filter(|&x| x)
        .count()
}

#[aoc(day4, part2)]
pub fn part2(input: &str) -> usize {
    input
        .lines()
        .map(|line| {
            let words: Vec<_> = line
                .split_whitespace()
                .map(|w| {
                    let mut w: Vec<_> = w.chars().collect();
                    w.sort();
                    w
                })
                .collect();
            let words_count = words.len();
            let words_set: HashSet<_> = words.into_iter().collect();
            words_count == words_set.len()
        })
        .filter(|&x| x)
        .count()
}

#[cfg(test)]
mod tests {}

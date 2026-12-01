use std::collections::HashMap;

#[aoc(day11, part1)]
pub fn part1(input: &str) -> usize {
    let (mut x, mut y) = (0, 0);
    for step in input.split(",") {
        match step {
            "n" => {
                y += 1;
            }
            "ne" => {
                y += 1;
                x += 1;
            }
            "nw" => {
                y += 1;
                x -= 1;
            }
            "s" => {
                y -= 1;
            }
            "se" => {
                y -= 1;
                x += 1;
            }
            "sw" => {
                y -= 1;
                x -= 1;
            }
            s => unreachable!("{s}"),
        }
    }
    let mut dist = HashMap::new();
    dist.insert((0, 0), 0);
    let mut queue = vec![(0, 0)];
    loop {
        break;
    }
    0
}

#[aoc(day11, part2)]
pub fn part2(input: &str) -> usize {
    0
}

#[cfg(test)]
mod tests {}

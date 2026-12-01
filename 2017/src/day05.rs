#[aoc(day5, part1)]
pub fn part1(input: &str) -> usize {
    let mut jumps: Vec<i32> = input.lines().map(|line| line.parse().unwrap()).collect();
    let mut steps = 0;
    let mut i = 0;
    loop {
        steps += 1;
        let ii = (i as i32 + jumps[i]) as usize;
        if ii >= jumps.len() {
            break;
        }
        jumps[i] += 1;
        i = ii;
    }
    steps
}

#[aoc(day5, part2)]
pub fn part2(input: &str) -> usize {
    let mut jumps: Vec<i32> = input.lines().map(|line| line.parse().unwrap()).collect();
    let mut steps = 0;
    let mut i = 0;
    loop {
        steps += 1;
        let ii = (i as i32 + jumps[i]) as usize;
        if ii >= jumps.len() {
            break;
        }
        jumps[i] += if jumps[i] >= 3 { -1 } else { 1 };
        i = ii;
    }
    steps
}

#[cfg(test)]
mod tests {
    #[test]
    fn part1() {
        let input = "0
3
0
1
-3";
        assert_eq!(super::part1(input), 5);
    }

    #[test]
    fn part2() {
        let input = "0
3
0
1
-3";
        assert_eq!(super::part2(input), 10);
    }
}

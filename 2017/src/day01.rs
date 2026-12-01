#[aoc(day1, part1)]
pub fn part1(input: &str) -> u32 {
    let data: Vec<_> = input.chars().map(|c| c.to_digit(10).unwrap()).collect();
    let mut total = 0;
    for i in 0..data.len() {
        let a = data[i];
        let b = data[(i + 1) % data.len()];
        if a == b {
            total += a;
        }
    }
    total
}

#[aoc(day1, part2)]
pub fn part2(input: &str) -> u32 {
    let data: Vec<_> = input.chars().map(|c| c.to_digit(10).unwrap()).collect();
    let mut total = 0;
    for i in 0..data.len() {
        let a = data[i];
        let next_i = (i + (data.len() / 2)) % data.len();
        let b = data[next_i];
        if a == b {
            total += a;
        }
    }
    total
}

#[cfg(test)]
mod tests {
    #[test]
    fn part2() {
        assert_eq!(super::part2("1212"), 6);
        assert_eq!(super::part2("1221"), 0);
        assert_eq!(super::part2("123425"), 4);
        assert_eq!(super::part2("123123"), 12);
        assert_eq!(super::part2("12131415"), 4);
    }
}

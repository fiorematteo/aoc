use std::collections::HashMap;

#[aoc(day8, part1)]
pub fn part1(input: &str) -> i32 {
    let mut registers: HashMap<&str, i32> = HashMap::new();
    for line in input.lines() {
        let mut parts = line.split_whitespace();
        let register_target = parts.next().unwrap();
        let op = parts.next().unwrap();
        let value_op: i32 = parts.next().unwrap().parse().unwrap();
        parts.next();
        let register_cond = parts.next().unwrap();
        let cond = parts.next().unwrap();
        let value_cond: i32 = parts.next().unwrap().parse().unwrap();

        let register_cond = registers.entry(register_cond).or_default();
        if match cond {
            ">" => *register_cond > value_cond,
            "<" => *register_cond < value_cond,
            ">=" => *register_cond >= value_cond,
            "<=" => *register_cond <= value_cond,
            "==" => *register_cond == value_cond,
            "!=" => *register_cond != value_cond,
            _ => unreachable!(),
        } {
            *registers.entry(register_target).or_default() +=
                value_op * if op == "inc" { 1 } else { -1 };
        }
    }
    *registers.values().max().unwrap()
}

#[aoc(day8, part2)]
pub fn part2(input: &str) -> i32 {
    let mut highest = 0;
    let mut registers: HashMap<&str, i32> = HashMap::new();
    for line in input.lines() {
        let mut parts = line.split_whitespace();
        let register_target = parts.next().unwrap();
        let op = parts.next().unwrap();
        let value_op: i32 = parts.next().unwrap().parse().unwrap();
        parts.next();
        let register_cond = parts.next().unwrap();
        let cond = parts.next().unwrap();
        let value_cond: i32 = parts.next().unwrap().parse().unwrap();

        let register_cond = registers.entry(register_cond).or_default();
        if match cond {
            ">" => *register_cond > value_cond,
            "<" => *register_cond < value_cond,
            ">=" => *register_cond >= value_cond,
            "<=" => *register_cond <= value_cond,
            "==" => *register_cond == value_cond,
            "!=" => *register_cond != value_cond,
            _ => unreachable!(),
        } {
            *registers.entry(register_target).or_default() +=
                value_op * if op == "inc" { 1 } else { -1 };
            highest = highest.max(registers[register_target]);
        }
    }
    highest
}

#[cfg(test)]
mod tests {
    #[test]
    fn part1() {
        let input = "b inc 5 if a > 1
a inc 1 if b < 5
c dec -10 if a >= 1
c inc -20 if c == 10";
        assert_eq!(super::part1(input), 1);
    }
}

use std::collections::HashMap;

#[aoc(day3, part1)]
pub fn part1(input: &str) -> i64 {
    let n = input.parse::<u64>().unwrap();
    let k = (((n as f64).sqrt() - 1.0) / 2.0).ceil() as i64;
    let max = (2 * k + 1).pow(2);
    let d = max - n as i64;

    let y = k;
    let x = k - d
        + if d <= 2 * k {
            0
        } else if d <= 4 * k {
            2 * k
        } else if d <= 6 * k {
            4 * k
        } else {
            6 * k
        };
    x.abs() + y.abs()
}

#[derive(Hash, PartialEq, Eq, Clone, Copy)]
enum Dir {
    Right,
    Left,
    Up,
    Down,
}

impl Dir {
    fn offset(&self) -> (i32, i32) {
        match self {
            Dir::Right => (1, 0),
            Dir::Left => (-1, 0),
            Dir::Up => (0, 1),
            Dir::Down => (0, -1),
        }
    }

    fn ccw(&self) -> Self {
        match self {
            Dir::Right => Dir::Up,
            Dir::Left => Dir::Down,
            Dir::Up => Dir::Left,
            Dir::Down => Dir::Right,
        }
    }
}

#[aoc(day3, part2)]
pub fn part2(input: &str) -> u32 {
    let target: u32 = input.parse().unwrap();
    let (mut x, mut y) = (0, 0);
    let mut dir = Dir::Right;
    let mut spiral = HashMap::new();
    spiral.insert((x, y), 1);
    loop {
        let left = dir.ccw();
        let (dx, dy) = left.offset();
        if !spiral.contains_key(&(x + dx, y + dy)) {
            dir = left;
        }
        let (dx, dy) = dir.offset();
        x += dx;
        y += dy;
        let mut new_value = 0;
        for dx in -1..=1 {
            for dy in -1..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                new_value += *spiral.get(&(x + dx, y + dy)).unwrap_or(&0);
            }
        }
        spiral.insert((x, y), new_value);

        if new_value > target {
            return new_value;
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn part1() {
        assert_eq!(super::part1("1"), 0);
        assert_eq!(super::part1("12"), 3);
        assert_eq!(super::part1("23"), 2);
        assert_eq!(super::part1("1024"), 31);
    }
}

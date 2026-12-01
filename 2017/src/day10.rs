#[aoc(day10, part1)]
pub fn part1(input: &str) -> usize {
    solve_part1::<256>(input)
}

fn solve_part1<const SIZE: usize>(input: &str) -> usize {
    let mut numbers = [0; SIZE];
    for i in 0..SIZE {
        numbers[i] = i;
    }
    let lengths: Vec<_> = input
        .split(",")
        .map(|n| n.parse::<usize>().unwrap())
        .collect();
    (_, _, numbers) = twist(0, 0, numbers, &lengths);
    numbers[0] * numbers[1]
}

fn twist<const SIZE: usize>(
    mut pos: usize,
    mut skip: usize,
    mut numbers: [usize; SIZE],
    lengths: &[usize],
) -> (usize, usize, [usize; SIZE]) {
    for x in lengths {
        for k in 0..x / 2 {
            let i = (pos + k) % SIZE;
            let j = (pos + x - k - 1) % SIZE;
            numbers.swap(i, j);
        }
        pos = pos + skip + x;
        skip = skip + 1;
    }
    (pos, skip, numbers)
}

#[aoc(day10, part2)]
pub fn part2(input: &str) -> String {
    solve_part2::<256>(input)
}

fn solve_part2<const SIZE: usize>(input: &str) -> String {
    let mut numbers = [0; SIZE];
    for i in 0..SIZE {
        numbers[i] = i;
    }
    let lengths: Vec<_> = input
        .chars()
        .map(|n| n as usize)
        .chain([17, 31, 73, 47, 23].into_iter())
        .collect();

    let (mut pos, mut skip) = (0, 0);
    for _ in 0..64 {
        (pos, skip, numbers) = twist(pos, skip, numbers, &lengths);
    }

    let mut dense_hash = vec![0; 16];
    for i in 0..16 {
        for j in 0..16 {
            dense_hash[i] ^= numbers[i * 16 + j];
        }
    }
    let mut out = String::new();
    for c in dense_hash {
        out.push_str(&format!("{:02x}", c));
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn part1() {
        let out = super::solve_part1::<5>("3,4,1,5");
        assert_eq!(out, 12);
    }

    #[test]
    fn part2() {
        assert_eq!(
            super::solve_part2::<256>(""),
            "a2582a3a0e66e6e86e3812dcb672a272"
        );
        assert_eq!(
            super::solve_part2::<256>(""),
            "a2582a3a0e66e6e86e3812dcb672a272"
        );
        assert_eq!(
            super::solve_part2::<256>("AoC 2017"),
            "33efeb34ea91902bb2f59c9920caa6cd"
        );
        assert_eq!(
            super::solve_part2::<256>("1,2,3"),
            "3efbe78a8d82f29979031a4aa0b16a9d"
        );
        assert_eq!(
            super::solve_part2::<256>("1,2,4"),
            "63960835bcdc130f0b66d7ff4f6a5a8e"
        );
    }
}

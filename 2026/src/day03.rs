#[aoc(day3, part1)]
pub fn part1(input: &str) -> usize {
    let map: Vec<Vec<bool>> = input
        .lines()
        .map(|l| l.chars().map(|x| x == '#').collect())
        .collect();
    let max_y = map.len();
    let max_x = map[0].len();
    let mut total = 0;
    for y in 0..max_y {
        for x in 0..max_x {
            if !map[y][x] {
                continue;
            }
            for size in 1..(max_y - y).min(max_x - x) {
                if map[y][x + size] && map[y + size][x] && map[y + size][x + size] {
                    total += 1;
                }
            }
        }
    }
    total
}

#[aoc(day3, part2)]
pub fn part2(input: &str) -> usize {
    let map: Vec<Vec<bool>> = input
        .lines()
        .map(|l| l.chars().map(|x| x == '#').collect())
        .collect();
    let max_y = map.len();
    let max_x = map[0].len();
    let mut total = 0;
    for y in 0..max_y {
        for x in 0..max_x {
            if !map[y][x] {
                continue;
            }

            for size in 1..(max_y - y).min(max_x - x) {
                if map[y][x + size] && map[y + size][x] && map[y + size][x + size] {
                    total += 1;
                }
            }
            for yy in y + 1..max_y {
                for xx in x + 1..max_x {
                    if !map[yy][xx] {
                        continue;
                    }
                    let dy = yy - y;
                    let dx = xx - x;
                    if (xx >= dy && yy + dx >= dy && xx >= dy && xx - dy >= dx)
                        && (yy + dx < max_y && yy + dx - dy < max_y)
                        && map[yy + dx][xx - dy]
                        && map[yy + dx - dy][xx - dy - dx]
                    {
                        // println!(
                        //     "square at ({:?}) ({:?}) ({:?}) ({:?})",
                        //     (y, x),
                        //     (yy, xx),
                        //     (yy + dx, xx - dy),
                        //     (yy + dx - dy, xx - dy - dx)
                        // );
                        total += 1;
                    }
                }
            }
        }
    }
    total
}

#[test]
fn part1_test() {
    let input = "#.#.#
.....
#.#.#
.....
#.#.#";
    assert_eq!(part1(input), 5);
}

#[test]
fn part2_test() {
    let input = "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";
    assert_eq!(part2(input), 6);

    let input = "#######
#######
#######
#######
#######
#######
#######";
    assert_eq!(part2(input), 196);

    let input = "#.###
.##.#
##.##
.#.#.
.##.#";
    assert_eq!(part2(input), 5);
}

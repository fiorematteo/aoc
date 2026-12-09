use std::collections::VecDeque;

const MAP_SIZE: usize = 140;

#[aoc(day9, part1)]
pub fn part1(input: &str) -> usize {
    let mut map = [['#'; MAP_SIZE]; MAP_SIZE];
    for (i, line) in input.lines().enumerate() {
        for (j, c) in line.chars().enumerate() {
            map[i][j] = c;
        }
    }

    fill_obvious(&mut map);
    cost(&map)
}

#[aoc(day9, part2)]
pub fn part2(input: &str) -> usize {
    let mut map = [['#'; MAP_SIZE]; MAP_SIZE];
    for (i, line) in input.lines().enumerate() {
        for (j, c) in line.chars().enumerate() {
            map[i][j] = c;
        }
    }

    fill_obvious(&mut map);

    assert!(solve(&mut map));

    cost(&map)
}

const PIPES: [char; 6] = ['|', '-', 'F', 'L', 'J', '7'];

#[derive(Clone, Copy)]
enum Dir {
    Up,
    Down,
    Left,
    Right,
}
use Dir::*;

const DIRS: [Dir; 4] = [Up, Down, Left, Right];

impl Dir {
    fn opposite(self) -> Dir {
        match self {
            Up => Down,
            Down => Up,
            Left => Right,
            Right => Left,
        }
    }

    fn step(self, y: usize, x: usize) -> Option<(usize, usize)> {
        let (y, x) = match self {
            Up => (y.checked_sub(1)?, x),
            Down => (y + 1, x),
            Left => (y, x.checked_sub(1)?),
            Right => (y, x + 1),
        };
        (y < MAP_SIZE && x < MAP_SIZE).then_some((y, x))
    }
}

fn fill_obvious(map: &mut [[char; MAP_SIZE]; MAP_SIZE]) {
    loop {
        let mut done = true;
        for y in 0..MAP_SIZE {
            for x in 0..MAP_SIZE {
                if map[y][x] != '.' {
                    continue;
                }
                let options: Vec<_> = PIPES
                    .iter()
                    .copied()
                    .filter(|&p| fits(map, y, x, p))
                    .collect();
                if options.len() == 1 {
                    map[y][x] = options[0];
                    done = false;
                }
            }
        }
        if done {
            break;
        }
    }
}

fn cost(map: &[[char; MAP_SIZE]; MAP_SIZE]) -> usize {
    let mut cost = 0;
    for (y, row) in map.iter().enumerate() {
        for (x, c) in row.iter().enumerate() {
            let pos_cost = (y + 1) + x * 1000;
            cost += pos_cost
                * match c {
                    '.' | '#' => 0,
                    '|' => 2,
                    '-' => 3,
                    'F' => 5,
                    '7' => 7,
                    'L' => 11,
                    'J' => 13,
                    _ => unreachable!(),
                };
        }
    }
    cost
}

fn connects_to(tile: char, dir: Dir) -> bool {
    matches!(
        (tile, dir),
        ('.', _)
            | ('|', Up | Down)
            | ('-', Left | Right)
            | ('F', Down | Right)
            | ('L', Up | Right)
            | ('J', Up | Left)
            | ('7', Down | Left)
    )
}

fn fits(map: &[[char; MAP_SIZE]; MAP_SIZE], y: usize, x: usize, pipe: char) -> bool {
    DIRS.iter().all(|&dir| match dir.step(y, x) {
        None => !connects_to(pipe, dir),
        Some((ny, nx)) => {
            let neighbor = map[ny][nx];
            if connects_to(pipe, dir) {
                connects_to(neighbor, dir.opposite())
            } else {
                neighbor == '.' || !connects_to(neighbor, dir.opposite())
            }
        }
    })
}

fn check(map: &[[char; MAP_SIZE]; MAP_SIZE], strict: bool) -> bool {
    let mut total = 0;
    let mut start = None;

    for y in 0..MAP_SIZE {
        for x in 0..MAP_SIZE {
            let tile = map[y][x];
            if tile == '#' {
                continue;
            }
            total += 1;
            if start.is_none() {
                start = Some((y, x));
            }

            if tile == '.' {
                if strict || !PIPES.iter().any(|&p| fits(map, y, x, p)) {
                    return false;
                }
            } else {
                for dir in DIRS {
                    if !connects_to(tile, dir) {
                        continue;
                    }
                    let Some((ny, nx)) = dir.step(y, x) else {
                        return false;
                    };
                    if !connects_to(map[ny][nx], dir.opposite()) {
                        return false;
                    }
                }
            }
        }
    }

    let Some(start) = start else { return !strict };

    let mut visited = [[false; MAP_SIZE]; MAP_SIZE];
    let mut queue = VecDeque::new();
    visited[start.0][start.1] = true;
    queue.push_back(start);
    let mut seen = 1;

    while let Some((y, x)) = queue.pop_front() {
        for dir in DIRS {
            if !connects_to(map[y][x], dir) {
                continue;
            }
            let Some((ny, nx)) = dir.step(y, x) else {
                continue;
            };
            if visited[ny][nx] || !connects_to(map[ny][nx], dir.opposite()) {
                continue;
            }
            visited[ny][nx] = true;
            seen += 1;
            queue.push_back((ny, nx));
        }
    }

    seen == total
}

fn solve(map: &mut [[char; MAP_SIZE]; MAP_SIZE]) -> bool {
    let mut best: Option<(usize, usize, Vec<char>)> = None;
    'outer: for y in 0..MAP_SIZE {
        for x in 0..MAP_SIZE {
            if map[y][x] != '.' {
                continue;
            }
            let candidates: Vec<char> = PIPES
                .iter()
                .copied()
                .filter(|&p| fits(map, y, x, p))
                .collect();
            if candidates.is_empty() {
                return false;
            }
            let count = candidates.len();
            if best.as_ref().is_none_or(|b| count < b.2.len()) {
                best = Some((y, x, candidates));
                if count == 1 {
                    break 'outer;
                }
            }
        }
    }

    let Some((y, x, candidates)) = best else {
        return check(map, true);
    };

    for pipe in candidates {
        map[y][x] = pipe;
        if check(map, false) && solve(map) {
            return true;
        }
    }
    map[y][x] = '.';
    false
}

#[test]
fn part1_test() {
    let input = "F-7
|#|
L-J";
    assert_eq!(part1(input), 50104);

    let input = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";
    assert_eq!(part1(input), 1853455);
}

#[test]
fn part2_test() {
    let input = "F-7
|#|
L-J";
    assert_eq!(part2(input), 50104);
    let input = "F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ";
    assert_eq!(part2(input), 662985);
}

use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, VecDeque},
};

fn bfs(map: &[Vec<char>]) -> Vec<Vec<usize>> {
    let height = map.len();
    let width = map[0].len();

    let mut dist = vec![vec![usize::MAX; width]; height];
    let mut queue = VecDeque::new();

    for y in 0..height {
        for x in 0..width {
            if map[y][x] == 'S' {
                dist[y][x] = 0;
                queue.push_back((y, x));
            }
        }
    }

    while let Some((y, x)) = queue.pop_front() {
        for (dy, dx) in [(1isize, 0isize), (-1, 0), (0, 1), (0, -1)] {
            let yy = y as isize + dy;
            let xx = x as isize + dx;

            if yy < 0 || yy >= height as isize || xx < 0 || xx >= width as isize {
                continue;
            }

            let (yy, xx) = (yy as usize, xx as usize);

            if map[yy][xx] == '#' || dist[yy][xx] != usize::MAX {
                continue;
            }

            dist[yy][xx] = dist[y][x] + 1;
            queue.push_back((yy, xx));
        }
    }

    dist
}

#[aoc(day10, part1)]
pub fn part1(input: &str) -> usize {
    let mut cost = 1;

    for region in input.split("\n\n") {
        let mut robots = Vec::new();
        let mut map = Vec::new();

        for (y, line) in region.lines().enumerate() {
            map.push(Vec::new());
            for (x, c) in line.chars().enumerate() {
                map[y].push(c);
                if c == '@' {
                    robots.push((y, x));
                }
            }
        }

        let dist = bfs(&map);
        let region_cost: usize = robots.iter().map(|&(y, x)| dist[y][x]).sum();

        cost *= region_cost;
    }

    cost
}

#[aoc(day10, part2)]
pub fn part2(input: &str) -> usize {
    let mut cost = 1;

    for region in input.split("\n\n") {
        let mut robots = Vec::new();
        let mut map = Vec::new();

        for (y, line) in region.lines().enumerate() {
            map.push(Vec::new());
            for (x, c) in line.chars().enumerate() {
                map[y].push(c);
                if c == '@' {
                    robots.push((y, x));
                }
            }
        }

        let heuristic = bfs(&map);
        let h = |robots: &[(usize, usize)]| -> usize {
            robots
                .iter()
                .map(|&(y, x)| heuristic[y][x])
                .max()
                .unwrap_or(0)
        };

        let mut queue = BinaryHeap::new();
        let mut dist = HashMap::new();

        dist.insert(robots.clone(), 0);
        queue.push(Reverse((h(&robots), 0, robots)));

        let mut region_cost = 0;
        while let Some(Reverse((_, cost, robots))) = queue.pop() {
            if robots.iter().all(|&(y, x)| map[y][x] == 'S') {
                region_cost = cost;
                break;
            }

            for (dy, dx) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let mut new_robots = robots.clone();

                for (y, x) in &mut new_robots {
                    let yy = *y as isize + dy;
                    let xx = *x as isize + dx;
                    let (yy, xx) = (yy as usize, xx as usize);

                    if map[yy][xx] != '#' {
                        *y = yy;
                        *x = xx;
                    }
                }

                if dist.get(&new_robots).is_some() {
                    continue;
                }

                let new_cost = cost + 1;
                dist.insert(new_robots.clone(), new_cost);
                queue.push(Reverse((new_cost + h(&new_robots), new_cost, new_robots)));
            }
        }

        println!("Visited states: {}", dist.len());
        cost *= region_cost;
    }

    cost
}

#[test]
fn part1_test() {
    let input = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################";
    assert_eq!(part1(input), 28);
}

#[test]
fn part2_test() {
    let input = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################";
    assert_eq!(part2(input), 21);

    let input = "#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################";
    assert_eq!(part2(input), 16);

    let input = "#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";
    assert_eq!(part2(input), 34);
}

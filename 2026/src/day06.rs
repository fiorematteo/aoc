use std::collections::VecDeque;

#[aoc(day6, part1)]
pub fn part1(input: &str) -> usize {
    const MAP_SIZE: usize = 5000;
    let mut map = vec![vec![false; MAP_SIZE]; MAP_SIZE];
    for line in input.lines() {
        let (i, rest) = line.split_once('-').unwrap();
        let i: usize = i.parse::<usize>().unwrap() - 1;
        for j in rest.split(',') {
            let j: usize = j.parse::<usize>().unwrap() - 1;
            map[i][j] = true;
            map[j][i] = true;
        }
    }

    let corners = map
        .iter()
        .enumerate()
        .filter(|(_, row)| row.iter().filter(|&&x| x).count() == 2)
        .map(|(i, _)| dist(&map, i))
        .collect::<Vec<_>>();
    assert_eq!(corners.len(), 4);

    for i in 0..MAP_SIZE {
        if corners[0][i] == corners[1][i]
            && corners[1][i] == corners[2][i]
            && corners[2][i] == corners[3][i]
        {
            return i + 1;
        }
    }
    unreachable!()
}

fn dist(map: &[Vec<bool>], i: usize) -> Vec<u32> {
    let mut dist = vec![u32::MAX; map.len()];
    let mut queue: VecDeque<usize> = VecDeque::new();
    queue.push_back(i);
    dist[i] = 0;
    while let Some(u) = queue.pop_front() {
        for v in 0..map.len() {
            if map[u][v] && dist[v] == u32::MAX {
                dist[v] = dist[u] + 1;
                queue.push_back(v);
            }
        }
    }
    dist
}

#[aoc(day6, part2)]
pub fn part2(input: &str) -> usize {
    const MAP_SIZE: usize = 5000;
    let mut map = vec![vec![false; MAP_SIZE]; MAP_SIZE];
    for line in input.lines() {
        let (i, rest) = line.split_once('-').unwrap();
        let i: usize = i.parse::<usize>().unwrap() - 1;
        for j in rest.split(',') {
            let j: usize = j.parse::<usize>().unwrap() - 1;
            map[i][j] = true;
            map[j][i] = true;
        }
    }

    let dist_a = dist(&map, 0)[2025] as i32; // 47, 30
    let dist_b = dist(&map, 1)[2025] as i32; // 29, 59
    let dist_c = dist(&map, 2)[2025] as i32; // 56, 35
    let dist_d = dist(&map, 367)[2025] as i32; // random point 56, 41

    let (x_a, y_a) = (47_i32, 30_i32);
    let (x_b, y_b) = (29_i32, 59_i32);
    let (x_c, y_c) = (56_i32, 35_i32);
    let (x_d, y_d) = (56_i32, 41_i32);

    let (u_a, v_a) = (x_a + y_a, x_a - y_a);
    let (u_b, v_b) = (x_b + y_b, x_b - y_b);
    let (u_c, v_c) = (x_c + y_c, x_c - y_c);
    let (u_d, v_d) = (x_d + y_d, x_d - y_d);

    let l_u = (u_a - dist_a).max((u_b - dist_b).max(u_c - dist_c)).max(u_d - dist_d);
    let r_u = (u_a + dist_a).min((u_b + dist_b).min(u_c + dist_c)).min(u_d + dist_d);
    let l_v = (v_a - dist_a).max((v_b - dist_b).max(v_c - dist_c)).max(v_d - dist_d);
    let r_v = (v_a + dist_a).min((v_b + dist_b).min(v_c + dist_c)).min(v_d + dist_d);

    for u in [l_u, r_u] {
        for v in [l_v, r_v] {
            if (u - u_a).abs().max((v - v_a).abs()) == dist_a
                && (u - u_b).abs().max((v - v_b).abs()) == dist_b
                && (u - u_c).abs().max((v - v_c).abs()) == dist_c
            {
                let x = (u + v) / 2;
                let y = (u - v) / 2;
                println!("{},{}", x, y);
            }
        }
    }

    0
}

#[test]
fn part1_test() {
    let input = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
    assert_eq!(part1(input), 6);
}

#[test]
fn part2_test() {}

#[aoc(day11, part1)]
pub fn part1(input: &str) -> i128 {
    let mut acc = 2026;
    for line in input.lines() {
        if line.contains("if") {
            let mut cond = line
                .split_once(" if ")
                .unwrap()
                .1
                .split_whitespace()
                .skip(1);
            let (op, v): (_, i128) = (cond.next().unwrap(), cond.next().unwrap().parse().unwrap());
            if op.starts_with('>') && acc <= v {
                continue;
            } else if op.starts_with('<') && acc >= v {
                continue;
            }
        }

        let mut parts = line.split_whitespace().skip(2);
        let (v1, op, v2) = (
            parts.next().unwrap(),
            parts.next().unwrap(),
            parts.next().unwrap(),
        );
        let v1: i128 = v1.parse().unwrap_or(acc);
        let v2: i128 = v2.parse().unwrap_or(acc);

        if op == "+" {
            acc = v1 + v2;
        } else if op == "-" {
            acc = v1 - v2;
        } else {
            unreachable!()
        }
    }
    acc
}

type Range = (i128, i128, i128);

fn contains(range: Range, x: i128) -> bool {
    range.0 <= x && x <= range.1
}

fn apply(range: Range, line: &str) -> Range {
    if range.0 > range.1 {
        return range;
    }

    let mut parts = line.split_whitespace().skip(2);
    let (v1, op, v2) = (
        parts.next().unwrap(),
        parts.next().unwrap(),
        parts.next().unwrap(),
    );

    let eval = |x: i128| {
        let v1 = v1.parse().unwrap_or(x);
        let v2 = v2.parse().unwrap_or(x);

        if op == "+" {
            v1.saturating_add(v2)
        } else if op == "-" {
            v1.saturating_sub(v2)
        } else {
            unreachable!()
        }
    };

    let a = eval(range.0);
    let b = eval(range.1);

    (a.min(b), a.max(b), range.2)
}

fn normalize(ranges: Vec<Range>) -> Vec<Range> {
    let mut count_deltas: Vec<(i128, i128)> = Vec::new();
    for (lo, hi, c) in ranges {
        if lo <= hi {
            count_deltas.push((lo, c));
            count_deltas.push((hi + 1, -c));
        }
    }
    count_deltas.sort();

    let mut change_point: Vec<(i128, i128)> = Vec::new();
    let mut cur = 0;
    let mut i = 0;
    while i < count_deltas.len() {
        let pos = count_deltas[i].0;
        while i < count_deltas.len() && count_deltas[i].0 == pos {
            cur += count_deltas[i].1;
            i += 1;
        }
        change_point.push((pos, cur));
    }

    let mut out: Vec<Range> = Vec::new();
    for win in change_point.windows(2) {
        let (a, b) = (win[0], win[1]);
        if a.1 > 0 {
            match out.last_mut() {
                Some(l) if l.1 + 1 == a.0 && l.2 == a.1 => l.1 = b.0 - 1,
                _ => out.push((a.0, b.0 - 1, a.1)),
            }
        }
    }
    out
}

#[aoc(day11, part2)]
pub fn part2(input: &str) -> i128 {
    let mut ranges = vec![(i128::MIN / 10, i128::MAX / 10, 1)];

    for line in input.lines() {
        println!("{}", ranges.len());
        ranges = ranges
            .iter()
            .flat_map(|&range| {
                if !line.contains("if") {
                    return vec![apply(range, line)];
                }
                let mut cond = line
                    .split_once(" if ")
                    .unwrap()
                    .1
                    .split_whitespace()
                    .skip(1);

                let (op, v): (_, i128) =
                    (cond.next().unwrap(), cond.next().unwrap().parse().unwrap());

                if op.starts_with('>') {
                    if contains(range, v) {
                        vec![
                            (range.0, v, range.2),
                            apply((v + 1, range.1, range.2), line),
                        ]
                    } else if range.0 > v {
                        vec![apply(range, line)]
                    } else {
                        vec![range]
                    }
                } else if op.starts_with('<') {
                    if contains(range, v) {
                        vec![
                            apply((range.0, v - 1, range.2), line),
                            (v, range.1, range.2),
                        ]
                    } else if range.1 < v {
                        vec![apply(range, line)]
                    } else {
                        vec![range]
                    }
                } else {
                    unreachable!()
                }
            })
            .filter(|r| r.0 <= r.1)
            .collect();

        ranges = normalize(ranges);
    }

    ranges
        .into_iter()
        .filter(|&range| contains(range, 2026))
        .map(|(_, _, count)| count)
        .sum()
}

#[test]
fn part1_test() {
    let input = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";
    assert_eq!(part1(input), 3545);
}

#[test]
fn part2_test() {
    let input = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";
    assert_eq!(part2(input), 40);
}

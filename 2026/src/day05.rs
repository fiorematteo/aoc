use std::collections::{BTreeMap, HashMap};

#[derive(Debug)]
enum Button {
    Backspace,
    Digit(u32),
    Mul(u32),
    Div(u32),
    Octal,
    Replace { from: String, to: String },
}

#[aoc(day5, part1)]
pub fn part1(input: &str) -> u32 {
    let buttons: Vec<_> = input
        .split_whitespace()
        .map(|b| b.split_once('[').unwrap().1.split_once(']').unwrap().0)
        .map(|b| {
            if b == "bksp" {
                Button::Backspace
            } else if b == "oct" {
                Button::Octal
            } else if b.starts_with('*') {
                Button::Mul(b.split_once('*').unwrap().1.parse().unwrap())
            } else if b.starts_with('/') {
                Button::Div(b.split_once('/').unwrap().1.parse().unwrap())
            } else if b.contains("->") {
                let (from, to) = b.split_once("->").unwrap();
                let (from, to) = (from.to_string(), to.to_string());
                Button::Replace { from, to }
            } else {
                Button::Digit(b.parse().unwrap())
            }
        })
        .collect();

    let mut visited: BTreeMap<u32, u32> = BTreeMap::new();
    let mut queue = vec![(0, 0)];
    while let Some((depth, value)) = queue.pop() {
        if depth > 3 {
            continue;
        }
        if let Some(&dd) = visited.get(&value) {
            if dd <= depth {
                continue;
            }
        }
        visited.insert(value, depth);

        for b in &buttons {
            let new_value = match b {
                Button::Backspace => {
                    let s = value.to_string();
                    if s.len() == 1 {
                        0
                    } else {
                        s.split_at(s.len() - 1).0.parse().unwrap()
                    }
                }
                Button::Digit(d) => value * 10 + d,
                Button::Mul(d) => value * d,
                Button::Div(d) => value / d,
                Button::Octal => {
                    let s = format!("{:o}", value);
                    s.parse().unwrap()
                }
                Button::Replace { from, to } => {
                    let s = value.to_string();
                    s.replace(from, to).parse().unwrap()
                }
            };
            queue.push((depth + 1, new_value));
        }
    }
    visited.keys().sum()
}

#[aoc(day5, part2)]
pub fn part2(input: &str) -> u32 {
    let buttons: Vec<_> = input
        .split_whitespace()
        .map(|b| b.split_once('[').unwrap().1.split_once(']').unwrap().0)
        .map(|b| {
            if b == "bksp" {
                Button::Backspace
            } else if b == "oct" {
                Button::Octal
            } else if b.starts_with('*') {
                Button::Mul(b.split_once('*').unwrap().1.parse().unwrap())
            } else if b.starts_with('/') {
                Button::Div(b.split_once('/').unwrap().1.parse().unwrap())
            } else if b.contains("->") {
                let (from, to) = b.split_once("->").unwrap();
                let (from, to) = (from.to_string(), to.to_string());
                Button::Replace { from, to }
            } else {
                Button::Digit(b.parse().unwrap())
            }
        })
        .collect();

    let mut visited: BTreeMap<u32, u32> = BTreeMap::new();
    let mut queue = vec![(0, 0)];
    while let Some((depth, value)) = queue.pop() {
        if let Some(&dd) = visited.get(&value) {
            if dd <= depth {
                continue;
            }
        }
        visited.insert(value, depth);

        for b in &buttons {
            let new_value = match b {
                Button::Backspace => {
                    let s = value.to_string();
                    if s.len() == 1 {
                        0
                    } else {
                        s.split_at(s.len() - 1).0.parse().unwrap()
                    }
                }
                Button::Digit(d) => value * 10 + d,
                Button::Mul(d) => value * d,
                Button::Div(d) => value / d,
                Button::Octal => {
                    let s = format!("{:o}", value);
                    s.parse().unwrap()
                }
                Button::Replace { from, to } => {
                    let s = value.to_string();
                    s.replace(from, to).parse().unwrap()
                }
            };
            if new_value <= 9999 {
                queue.push((depth + 1, new_value));
            }
        }
    }
    visited.keys().sum()
}

#[test]
fn part1_test() {
    let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
    assert_eq!(part1(input), 4268);
}

#[test]
fn part2_test() {}

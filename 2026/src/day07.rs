use std::collections::HashMap;
use z3::{ast::Real, Solver};

#[derive(Debug, Clone)]
enum Rule {
    At {
        x: i32,
        y: i32,
    },
    From {
        x: i32,
        y: i32,
        reference: String,
    },
    Between {
        reference1: String,
        reference2: String,
    },
}

#[aoc(day7, part1)]
pub fn part1(input: &str) -> String {
    let mut rules = HashMap::new();
    for line in input.lines() {
        let (name, rest) = line.split_once(" is ").unwrap();
        let rule = if rest.starts_with("at") {
            let (x, y) = rest.strip_prefix("at ").unwrap().split_once(',').unwrap();
            Rule::At {
                x: x.parse().unwrap(),
                y: y.parse().unwrap(),
            }
        } else if rest.contains("from") {
            let (coords, reference) = rest.split_once(" from ").unwrap();
            let coords = coords.replace('+', "");
            let (x, y) = coords.split_once(',').unwrap();
            Rule::From {
                x: x.parse().unwrap(),
                y: y.parse().unwrap(),
                reference: reference.to_string(),
            }
        } else if rest.contains("between") {
            let (reference1, reference2) = rest
                .strip_prefix("between ")
                .unwrap()
                .split_once(" and ")
                .unwrap();
            Rule::Between {
                reference1: reference1.to_string(),
                reference2: reference2.to_string(),
            }
        } else {
            unreachable!()
        };
        rules.insert(name.to_string(), rule);
    }

    let keys = rules.keys().cloned().collect::<Vec<_>>();
    loop {
        if let Rule::At { x, y } = rules["SHOVEL"] {
            return format!("{},{}", x, y);
        }
        for key in &keys {
            let rule = rules.get(key).unwrap();
            match rule {
                Rule::At { .. } => (),
                Rule::From { x, y, reference } => {
                    if let Some(Rule::At { x: ref_x, y: ref_y }) = rules.get(reference) {
                        rules.insert(
                            key.clone(),
                            Rule::At {
                                x: ref_x + x,
                                y: ref_y + y,
                            },
                        );
                    }
                }
                Rule::Between {
                    reference1,
                    reference2,
                } => {
                    if let (
                        Some(Rule::At {
                            x: ref1_x,
                            y: ref1_y,
                        }),
                        Some(Rule::At {
                            x: ref2_x,
                            y: ref2_y,
                        }),
                    ) = (rules.get(reference1), rules.get(reference2))
                    {
                        rules.insert(
                            key.clone(),
                            Rule::At {
                                x: (ref1_x + ref2_x) / 2,
                                y: (ref1_y + ref2_y) / 2,
                            },
                        );
                    }
                }
            }
        }
    }
}

#[aoc(day7, part2)]
pub fn part2(input: &str) -> String {
    let mut rules = Vec::new();
    for line in input.lines() {
        let (name, rest) = line.split_once(" is ").unwrap();
        let rule = if rest.starts_with("at") {
            let (x, y) = rest.strip_prefix("at ").unwrap().split_once(',').unwrap();
            Rule::At {
                x: x.parse().unwrap(),
                y: y.parse().unwrap(),
            }
        } else if rest.contains("from") {
            let (coords, reference) = rest.split_once(" from ").unwrap();
            let coords = coords.replace('+', "");
            let (x, y) = coords.split_once(',').unwrap();
            Rule::From {
                x: x.parse().unwrap(),
                y: y.parse().unwrap(),
                reference: reference.to_string(),
            }
        } else if rest.contains("between") {
            let (reference1, reference2) = rest
                .strip_prefix("between ")
                .unwrap()
                .split_once(" and ")
                .unwrap();
            Rule::Between {
                reference1: reference1.to_string(),
                reference2: reference2.to_string(),
            }
        } else {
            unreachable!()
        };
        rules.push((name.to_string(), rule));
    }

    let solver = Solver::new();
    let mut vars: HashMap<String, (Real, Real)> = HashMap::new();

    fn get_var(vars: &mut HashMap<String, (Real, Real)>, name: &str) -> (Real, Real) {
        if let Some(var) = vars.get(name) {
            return var.clone();
        }
        let x = Real::new_const(format!("{}_x", name));
        let y = Real::new_const(format!("{}_y", name));
        vars.insert(name.to_string(), (x.clone(), y.clone()));
        (x, y)
    }

    for (key, rule) in rules {
        let (sx, sy) = get_var(&mut vars, &key);
        match rule {
            Rule::At { x, y } => {
                solver.assert(sx.eq(Real::from_rational(x as _, 1)));
                solver.assert(sy.eq(Real::from_rational(y as _, 1)));
            }
            Rule::From { x, y, reference } => {
                let (ref_sx, ref_sy) = get_var(&mut vars, &reference);
                solver.assert(sx.eq(ref_sx + Real::from_rational(x as _, 1)));
                solver.assert(sy.eq(ref_sy + Real::from_rational(y as _, 1)));
            }
            Rule::Between {
                reference1,
                reference2,
            } => {
                let (ref1_sx, ref1_sy) = get_var(&mut vars, &reference1);
                let (ref2_sx, ref2_sy) = get_var(&mut vars, &reference2);
                solver.assert(sx.eq((ref1_sx + ref2_sx) / Real::from_rational(2, 1)));
                solver.assert(sy.eq((ref1_sy + ref2_sy) / Real::from_rational(2, 1)));
            }
        }
    }

    if solver.check() == z3::SatResult::Sat {
        for solution in solver.solutions([&vars["X"]], false) {
            println!("Solution: {:?}", solution);
        }
    }

    todo!()
}

#[test]
fn part1_test() {
    let input = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";
    assert_eq!(part1(input), "10185,13797");
}

#[test]
fn part2_test() {
    let input = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";
    assert_eq!(part2(input), "10185,13797");
}

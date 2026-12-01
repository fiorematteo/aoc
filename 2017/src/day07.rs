use std::collections::{BTreeMap, BTreeSet};

#[aoc(day7, part1)]
pub fn part1(input: &str) -> String {
    let mut parents: BTreeSet<&str> = BTreeSet::new();
    let mut nodes: BTreeSet<&str> = BTreeSet::new();
    for line in input.lines() {
        let (parent, rest) = line.split_once(' ').unwrap();
        let Some(children) = rest.split_once(" -> ") else {
            continue;
        };
        for child in children.1.split(", ") {
            parents.insert(child);
        }
        nodes.insert(parent);
    }

    nodes.difference(&parents).next().unwrap().to_string()
}

#[aoc(day7, part2)]
pub fn part2(input: &str) -> i32 {
    let mut tree: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    let mut nodes: BTreeMap<&str, u32> = BTreeMap::new();

    for line in input.lines() {
        let (parent, rest) = line.split_once(' ').unwrap();

        let Some((weight, children)) = rest.split_once(" -> ") else {
            nodes.insert(parent, rest[1..rest.len() - 1].parse().unwrap());
            continue;
        };

        tree.insert(parent, children.split(", ").collect());
        nodes.insert(parent, weight[1..weight.len() - 1].parse().unwrap());
    }

    fn get_total_weight<'a>(
        x: &'a str,
        tree: &'a BTreeMap<&str, Vec<&str>>,
        nodes: &BTreeMap<&str, u32>,
        cache: &mut BTreeMap<&'a str, u32>,
    ) -> u32 {
        if let Some(w) = cache.get(x) {
            return *w;
        }

        let w = nodes[x]
            + tree
                .get(x)
                .into_iter()
                .flat_map(|v| v.iter())
                .map(|n| get_total_weight(n, tree, nodes, cache))
                .sum::<u32>();

        cache.insert(x, w);
        w
    }

    let children = tree.values().flatten().collect::<BTreeSet<_>>();
    let root = nodes
        .keys()
        .collect::<BTreeSet<_>>()
        .difference(&children)
        .next()
        .unwrap()
        .to_string();

    let mut cache = BTreeMap::new();
    let mut node: &str = &root;
    let mut target = 0u32;

    loop {
        let weights = tree
            .get(node)
            .into_iter()
            .flatten()
            .map(|x| (*x, get_total_weight(x, &tree, &nodes, &mut cache)))
            .collect::<Vec<_>>();

        let mut freq = BTreeMap::<u32, u32>::new();
        for (_, weight) in &weights {
            *freq.entry(*weight).or_default() += 1;
        }

        if freq.len() <= 1 {
            let total = get_total_weight(node, &tree, &nodes, &mut cache);
            return nodes[node] as i32 + target as i32 - total as i32;
        }

        let (&correct_weight, _) = freq.iter().max_by_key(|(_, count)| **count).unwrap();
        target = correct_weight;
        node = weights
            .iter()
            .find(|(_, weight)| *weight != correct_weight)
            .unwrap()
            .0;
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn part2() {
        let input = "pbga (66)
xhth (57)
ebii (61)
havc (66)
ktlj (57)
fwft (72) -> ktlj, cntj, xhth
qoyq (66)
padx (45) -> pbga, havc, qoyq
tknk (41) -> ugml, padx, fwft
jptl (61)
ugml (68) -> gyxo, ebii, jptl
gyxo (61)
cntj (57)";
        assert_eq!(super::part2(input), 60);
    }
}

use launcher::{ExitCode, Result};

use std::collections::HashSet;

fn main() -> ExitCode {
    launcher::run("Day 7: Recursive Circus", parse, part1, part2)
}

struct Item {
    name: String,
    weight: u32,
    children: Vec<String>,
}

impl Item {
    fn parse(s: &str) -> Result<Self> {
        let parts = s.split(" -> ").collect::<Vec<&str>>();
        let (name, weight) = parts[0]
            .split_once(' ')
            .ok_or_else(|| format!("node `{s}` should contain name and weight"))?;
        let name = name.to_string();
        let weight = weight
            .strip_prefix('(')
            .and_then(|weight| weight.strip_suffix(')'))
            .ok_or_else(|| format!("node weight `{weight}` should be in parentheses"))?
            .parse::<u32>()
            .map_err(|_| format!("node weight `{weight}` should be integer"))?;
        let children = if parts.len() > 1 {
            parts[1]
                .split(", ")
                .map(|s| s.to_string())
                .collect::<Vec<String>>()
        } else {
            vec![]
        };
        Ok(Self {
            name,
            weight,
            children,
        })
    }
}

struct Node {
    weight: u32,
    children: Vec<Node>,
}

impl Node {
    fn corrected_weight(&self, w: &mut u32) -> u32 {
        if *w != u32::MAX {
            return 0;
        }
        let weights = self
            .children
            .iter()
            .map(|child| child.corrected_weight(w))
            .collect::<Vec<u32>>();
        if *w != u32::MAX {
            return 0;
        }
        let sum = weights.iter().sum::<u32>();
        if !weights.is_empty() {
            let (min, max) = (
                *weights.iter().min().unwrap(),
                *weights.iter().max().unwrap(),
            );
            let delta = max - min;
            if delta > 0 {
                let (val, is_inc) = if sum - delta == weights.len() as u32 * min {
                    (max, false)
                } else {
                    (min, true)
                };
                for (i, weight) in weights.iter().enumerate() {
                    if *weight == val {
                        *w = if is_inc {
                            self.children[i].weight + delta
                        } else {
                            self.children[i].weight - delta
                        };
                        return 0;
                    }
                }
            }
        }
        self.weight + sum
    }
}

fn parse(input: &str) -> Result<Vec<Item>> {
    input.lines().map(Item::parse).collect()
}

fn part1(nodes: &[Item]) -> Result<String> {
    Ok(root_node_name(nodes))
}

fn part2(nodes: &[Item]) -> Result<u32> {
    let root = root_node_name(nodes);
    let Some(tree) = tree_with_root(nodes, &root) else {
        return Err("root of the tower is not found".into());
    };
    let mut weight = u32::MAX;
    _ = tree.corrected_weight(&mut weight);
    Ok(weight)
}

fn tree_with_root(nodes: &[Item], name: &str) -> Option<Node> {
    let item = nodes.iter().find(|node| node.name == name)?;
    let children: Vec<Node> = item
        .children
        .iter()
        .filter_map(|child| tree_with_root(nodes, child))
        .collect();
    Some(Node {
        weight: item.weight,
        children,
    })
}

fn root_node_name(nodes: &[Item]) -> String {
    let siblings: HashSet<String> =
        HashSet::from_iter(nodes.iter().flat_map(|node| &node.children).cloned());

    nodes
        .iter()
        .filter(|node| !node.children.is_empty())
        .map(|node| node.name.clone())
        .filter(|name| !siblings.contains(name))
        .take(1)
        .collect::<String>()
}

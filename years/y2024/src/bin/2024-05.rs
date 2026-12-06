use algo::Vec2;
use launcher::{ExitCode, Result};

use std::collections::{HashMap, HashSet};

fn main() -> ExitCode {
    launcher::run("Day 5: Print Queue", parse, part1, part2)
}

struct PrintQueue {
    ordering_rules: Vec<(usize, usize)>,
    updates: Vec2<usize>,
}

fn parse(s: &str) -> Result<PrintQueue> {
    let (ordering_rules, page_numbers) = s
        .split_once("\n\n")
        .ok_or("no empty line between ordering rules and updates")?;

    let ordering_rules = ordering_rules
        .split("\n")
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|s| {
            let unknown = || format!("unknown ordering rule `{s}`");
            let (a, b) = s.split_once("|").ok_or_else(unknown)?;
            let a = a.parse::<usize>().map_err(|_| unknown())?;
            let b = b.parse::<usize>().map_err(|_| unknown())?;
            Ok((a, b))
        })
        .collect::<Result<Vec<_>>>()?;

    let updates = page_numbers
        .split("\n")
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|s| {
            s.split(",")
                .map(|s| {
                    s.parse::<usize>()
                        .map_err(|_| format!("unknown page number `{s}`").into())
                })
                .collect::<Result<Vec<_>>>()
        })
        .collect::<Result<Vec<_>>>()?;

    Ok(PrintQueue {
        ordering_rules,
        updates,
    })
}

type OrderMap = HashMap<usize, HashSet<usize>>;

fn is_correct(input: &[usize], order_map: &OrderMap) -> bool {
    let index_map = make_index_map(input);
    for (index, num) in input.iter().enumerate() {
        let Some(next_set) = order_map.get(num) else {
            continue;
        };
        let is_ok = next_set
            .iter()
            .filter_map(|val| index_map.get(val))
            .all(|val| *val > index);
        if !is_ok {
            return false;
        }
    }
    true
}

fn fix_order(input: &[usize], order_map: &OrderMap) -> Vec<usize> {
    let index_map = make_index_map(input);
    let mut priorities = input.iter().map(|value| (value, 0)).collect::<Vec<_>>();
    for (index, num) in input.iter().enumerate() {
        if let Some(next_set) = order_map.get(num) {
            priorities[index].1 += next_set.iter().filter_map(|val| index_map.get(val)).count();
        }
    }
    priorities.sort_by_key(|a| a.1);
    priorities.iter().map(|x| *x.0).collect::<Vec<_>>()
}

fn make_order_map(ordering_rules: &[(usize, usize)]) -> OrderMap {
    let mut order_map = OrderMap::new();
    for (a, b) in ordering_rules {
        let set = order_map.entry(*a).or_default();
        set.insert(*b);
    }
    order_map
}

fn make_index_map(input: &[usize]) -> HashMap<usize, usize> {
    let mut map = HashMap::<usize, usize>::new();
    for (i, val) in input.iter().enumerate() {
        map.insert(*val, i);
    }
    map
}

fn get_middle(arr: &[usize]) -> usize {
    let middle = arr.len() / 2;
    arr[middle]
}

fn part1(queue: &PrintQueue) -> Result<usize> {
    let order_map = make_order_map(&queue.ordering_rules);
    let sum = queue
        .updates
        .iter()
        .filter(|arr| is_correct(arr, &order_map))
        .map(|arr| get_middle(arr))
        .sum::<usize>();
    Ok(sum)
}

fn part2(queue: &PrintQueue) -> Result<usize> {
    let order_map = make_order_map(&queue.ordering_rules);
    let sum = queue
        .updates
        .iter()
        .filter(|arr| !is_correct(arr, &order_map))
        .map(|arr| fix_order(arr, &order_map))
        .map(|arr| get_middle(&arr))
        .sum::<usize>();
    Ok(sum)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_1() -> Result<()> {
        let queue = example()?;
        assert_eq!(part1(&queue)?, 143);
        Ok(())
    }

    #[test]
    fn case_2() -> Result<()> {
        let queue = example()?;
        assert_eq!(part2(&queue)?, 123);
        Ok(())
    }

    fn example() -> Result<PrintQueue> {
        let queue = parse(
            "47|53
97|13
97|61
97|47
75|29
61|13
75|53
29|13
97|29
53|29
61|53
97|53
61|29
47|13
75|47
97|75
47|61
75|61
47|29
75|13
53|13

75,47,61,53,29
97,61,53,29,13
75,29,13
75,97,47,61,53
61,13,29
97,13,75,29,47",
        )?;
        assert_eq!(21, queue.ordering_rules.len());
        assert_eq!(6, queue.updates.len());
        Ok(queue)
    }
}

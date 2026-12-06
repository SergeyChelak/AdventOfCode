use algo::{Direction, Point2d};
use launcher::{ExitCode, Result};

use std::collections::{HashMap, VecDeque};
use std::iter;

fn main() -> ExitCode {
    launcher::run("Day 21: Keypad Conundrum", parse, part1, part2)
}

type Position = Point2d<isize>;
type KeyMap = HashMap<Position, char>;

const NUMPAD: [[char; 3]; 4] = [
    ['7', '8', '9'],
    ['4', '5', '6'],
    ['1', '2', '3'],
    ['#', '0', 'A'],
];

const DIR_PAD: [[char; 3]; 2] = [['#', '^', 'A'], ['<', 'v', '>']];

fn parse(input: &str) -> Result<Vec<String>> {
    Ok(input.lines().map(str::to_string).collect())
}

fn part1(codes: &[String]) -> Result<usize> {
    codes.iter().map(|code| solve(code, 2)).sum()
}

fn part2(codes: &[String]) -> Result<usize> {
    codes.iter().map(|code| solve(code, 25)).sum()
}

type PathMap = HashMap<(char, char), Vec<String>>;

fn calculate_length(code: &str, depth: usize) -> usize {
    fn dfs(
        code: &str,
        depth: usize,
        path_map: &PathMap,
        memo: &mut HashMap<(String, usize), usize>,
    ) -> usize {
        let key = (code.to_string(), depth);
        if let Some(val) = memo.get(&key) {
            return *val;
        }
        if depth == 1 {
            let result = iter::once('A')
                .chain(code.chars())
                .zip(code.chars())
                .filter_map(|x| path_map.get(&x).and_then(|x| x.first()))
                .map(|x| x.len())
                .sum();

            memo.insert(key, result);
            return result;
        }

        let mut result = 0;
        for sub_codes in iter::once('A')
            .chain(code.chars())
            .zip(code.chars())
            .filter_map(|x| path_map.get(&x))
        {
            let mut tmp = usize::MAX;
            for sub_code in sub_codes {
                let val = dfs(sub_code, depth - 1, path_map, memo);
                tmp = tmp.min(val);
            }
            result += tmp;
        }

        memo.insert(key, result);
        result
    }

    let inputs = {
        let num_path_map = make_paths_map(&NUMPAD);
        code_to_direction(code, &num_path_map)
    };
    let dir_path_map = make_paths_map(&DIR_PAD);
    let mut memo = HashMap::new();
    let mut result = usize::MAX;
    for input in inputs {
        let val = dfs(&input, depth, &dir_path_map, &mut memo);
        result = result.min(val);
    }
    result
}

fn solve(code: &str, depth: usize) -> Result<usize> {
    let len = calculate_length(code, depth);
    let l = code.len();
    let numeric = code
        .get(..l.saturating_sub(1))
        .and_then(|s| s.parse::<usize>().ok())
        .ok_or_else(|| format!("unknown code `{code}`"))?;
    Ok(len * numeric)
}

fn code_to_direction(code: &str, path_map: &PathMap) -> Vec<String> {
    let input = iter::once('A')
        .chain(code.chars())
        .zip(code.chars())
        .filter_map(|(a, b)| path_map.get(&(a, b)))
        .cloned()
        .collect::<Vec<_>>();

    let input = cartesian_product(&input);
    let len = input.iter().map(|v| v.len()).min().unwrap_or_default();
    input
        .into_iter()
        .filter(|v| v.len() == len)
        .collect::<Vec<_>>()
}

fn make_paths_map<T: AsRef<[char]>>(pad: &[T]) -> PathMap {
    let map = make_map(pad);
    let mut paths = HashMap::new();
    for (k1, v1) in map.iter() {
        for (k2, v2) in map.iter() {
            let mut arr = find_paths(&map, *k1, *k2);
            arr.iter_mut().for_each(|s| s.push('A'));
            paths.insert((*v1, *v2), arr);
        }
    }
    paths
}

fn cartesian_product(inp: &[Vec<String>]) -> Vec<String> {
    fn dfs(inp: &[Vec<String>], current: String, section: usize, out: &mut Vec<String>) {
        if section == inp.len() {
            out.push(current);
            return;
        }
        for val in &inp[section] {
            let mut next = current.clone();
            next.push_str(val);
            dfs(inp, next, section + 1, out);
        }
    }

    let mut result = Vec::new();
    dfs(inp, String::new(), 0, &mut result);
    result
}

fn find_paths(map: &KeyMap, from: Position, to: Position) -> Vec<String> {
    let mut deque = VecDeque::new();
    deque.push_back(from);

    let mut path_map = HashMap::new();
    path_map.insert(from, vec![String::new()]);

    while let Some(elem) = deque.pop_front() {
        if elem == to {
            break;
        }
        let paths = path_map.get(&elem).expect("Bug (1)").clone();
        let len = paths.first().map(|x| x.len()).expect("Bug (2)");

        for direction in Direction::all() {
            let next = elem.moved_by(&direction);
            if !map.contains_key(&next) {
                continue;
            }
            let mut next_len = usize::MAX;
            if let Some(arr) = path_map.get(&next) {
                next_len = arr.first().map(|x| x.len()).expect("Bug (3)")
            }
            if next_len < 1 + len {
                continue;
            }

            let entry = path_map.entry(next).or_default();
            for s in paths.iter() {
                let mut p = s.clone();
                p.push(direction_char(direction));
                if !entry.contains(&p) {
                    entry.push(p);
                }
            }

            deque.push_back(next);
        }
    }

    path_map.get(&to).cloned().unwrap_or_default()
}

fn make_map<T: AsRef<[char]>>(pad: &[T]) -> KeyMap {
    let mut map = KeyMap::new();
    for (r, row) in pad.iter().enumerate() {
        for (c, val) in row.as_ref().iter().enumerate() {
            if *val == '#' {
                continue;
            }
            let p = Position::new(c as isize, r as isize);
            map.insert(p, *val);
        }
    }
    map
}

fn direction_char(value: Direction) -> char {
    match value {
        Direction::Up => '^',
        Direction::Down => 'v',
        Direction::Left => '<',
        Direction::Right => '>',
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex1() -> Result<()> {
        let codes = vec!["029A".to_string()];
        assert_eq!(68 * 29, part1(&codes)?);
        Ok(())
    }

    #[test]
    fn case_1() -> Result<()> {
        let codes = vec![
            "029A".to_string(),
            "980A".to_string(),
            "179A".to_string(),
            "456A".to_string(),
            "379A".to_string(),
        ];
        assert_eq!(126384, part1(&codes)?);
        Ok(())
    }

    #[test]
    fn make_pads() {
        assert_eq!(5, make_map(&DIR_PAD).len());
        assert_eq!(11, make_map(&NUMPAD).len());
    }
}

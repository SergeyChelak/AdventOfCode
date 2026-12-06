use launcher::{ExitCode, Result};

use std::collections::{HashMap, HashSet};

fn main() -> ExitCode {
    launcher::run("Day 7: No Space Left On Device", parse, part1, part2)
}

fn part1(fs: &FileSystem) -> Result<usize> {
    let mut acc = 0;
    for route in fs.keys() {
        let total = folder_size(fs, route);
        if total > 100000 {
            continue;
        }
        acc += total;
    }
    Ok(acc)
}

fn part2(fs: &FileSystem) -> Result<usize> {
    const DISK_SIZE: usize = 70000000;
    const ENOUGH_SIZE: usize = 30000000;

    let used_size = folder_size(fs, &Route::root());
    let free_space = DISK_SIZE
        .checked_sub(used_size)
        .ok_or("the files take more space than the disk has")?;

    let mut smallest: Option<usize> = None;
    for route in fs.keys() {
        let size = folder_size(fs, route);
        if free_space + size < ENOUGH_SIZE {
            continue;
        }
        smallest = smallest.map(|x| x.min(size)).or(Some(size));
    }

    smallest.ok_or("no folder is big enough to free the space".into())
}

#[derive(Debug, Clone, Hash, Eq, PartialEq)]
struct FileInfo {
    name: String,
    size: usize,
}

#[derive(Debug, Default, Clone)]
struct FolderInfo {
    files: HashSet<FileInfo>,
    folders: HashSet<String>,
}

#[derive(Debug, Clone, Hash, Eq, PartialEq)]
struct Route {
    raw: Vec<String>,
}

impl Route {
    fn root() -> Self {
        Self {
            raw: vec!["/".to_string()],
        }
    }

    fn appending<T: AsRef<str>>(&self, elem: T) -> Self {
        let mut raw = self.raw.clone();
        raw.push(elem.as_ref().to_string());
        Self { raw }
    }
}

type FileSystem = HashMap<Route, FolderInfo>;

fn parse(input: &str) -> Result<FileSystem> {
    let mut stack = vec![Route::root()];
    let mut map = FileSystem::new();

    let mut expect_output = false;
    for line in input.lines() {
        if line.starts_with("$") {
            expect_output = false;
            let command = line
                .strip_prefix("$ ")
                .ok_or_else(|| format!("unknown command `{line}`"))?;

            if command == "ls" {
                expect_output = true;
                continue;
            }

            if command.starts_with("cd") {
                let (_, path) = command
                    .split_once(' ')
                    .ok_or("cd without argument not allowed")?;

                match path {
                    "/" => stack = vec![Route::root()],
                    ".." => _ = stack.pop(),
                    _ => {
                        let route = stack.last().ok_or(ABOVE_ROOT)?.appending(path);
                        stack.push(route);
                    }
                }
                continue;
            }

            return Err(format!("unexpected command {command}").into());
        }

        if !expect_output {
            continue;
        }
        let (meta, name) = line
            .split_once(' ')
            .ok_or_else(|| format!("unknown ls output `{line}`"))?;
        let path = stack.last().ok_or(ABOVE_ROOT)?.clone();
        let entry = map.entry(path).or_default();
        if meta == "dir" {
            entry.folders.insert(name.to_string());
        } else {
            let size = meta
                .parse::<usize>()
                .map_err(|_| format!("invalid size of a file `{line}`"))?;
            let info = FileInfo {
                name: name.to_string(),
                size,
            };
            entry.files.insert(info);
        }
    }

    Ok(map)
}

const ABOVE_ROOT: &str = "`cd ..` leads above the root";

fn folder_size(fs: &FileSystem, route: &Route) -> usize {
    let Some(info) = fs.get(route) else {
        return 0;
    };
    let mut total = info.files.iter().map(|x| x.size).sum::<usize>();

    for folder in info.folders.iter() {
        let r = route.appending(folder);
        total += folder_size(fs, &r);
    }

    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_1() -> Result<()> {
        assert_eq!(part1(&example()?)?, 95437);
        Ok(())
    }

    #[test]
    fn case_2() -> Result<()> {
        assert_eq!(part2(&example()?)?, 24933642);
        Ok(())
    }

    fn example() -> Result<FileSystem> {
        let input = [
            "$ cd /",
            "$ ls",
            "dir a",
            "14848514 b.txt",
            "8504156 c.dat",
            "dir d",
            "$ cd a",
            "$ ls",
            "dir e",
            "29116 f",
            "2557 g",
            "62596 h.lst",
            "$ cd e",
            "$ ls",
            "584 i",
            "$ cd ..",
            "$ cd ..",
            "$ cd d",
            "$ ls",
            "4060174 j",
            "8033020 d.log",
            "5626152 d.ext",
            "7214296 k",
        ];
        parse(&input.join("\n"))
    }
}

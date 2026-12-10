# Advent of Code Solutions in Rust

This repository contains my solutions for the Advent of Code challenges for some years, implemented in the Rust programming language. Advent of Code is an annual online event where participants solve daily programming puzzles from December 1st to December 25th.

Each day is a small program of its own. The solutions of a year live in one crate, `years/yYYYY`, one file per day: `years/y2021/src/bin/2021-15.rs`.

## Prerequisites

To run the Rust solutions locally, you'll need to have Rust and Cargo installed on your system. If you don't have them installed, you can follow the official Rust installation guide [here](https://www.rust-lang.org/learn/get-started).

Downloading puzzle inputs needs `curl` and your Advent of Code session cookie saved in `etc/session`.

## Usage

Everything is done with the project tool, `cargo aoc`, from any folder of the project.

Run the current day and compare its answers with the accepted ones:

```
cargo aoc
```

Run a specific day (2017 day 5 for example):

```
cargo aoc run 2017 5
```

Start a new day: it is created from the template with its title, its input is downloaded and it becomes the current day. Without arguments it is the day after the current one:

```
cargo aoc new
cargo aoc new 2017 5
```

The input is asked for first. If the site does not give it (the session id is outdated, the puzzle is not open yet), the tool says why and creates nothing. Nothing that exists is overwritten: a day that already has its program is not created again, an input that is already there is not downloaded again.

Go back to a day that is already there, making it the current one:

```
cargo aoc use 2017 5
```

Other commands, all for the current day unless a year and a day are given:

```
cargo aoc test     # run the tests of the day
cargo aoc save     # keep the answers of the last run of the day as the accepted ones
cargo aoc input    # download the input of the day
cargo aoc check    # run all solved days (or those of one year: cargo aoc check 2017) and compare the answers
```

`save` does not run the day again: it takes the answers its last run left. Only a day that has no answers yet is run first.

On macOS a run can leave the answer in the clipboard, ready to be pasted on the site. It is the answer of the last part that gave one; an answer that is accepted already is not copied. Ask for it in `xtask/aoc.toml`:

```toml
[run]
copy_answer = true
```

On other systems the tool is built without this: the setting may stay in the file, it does nothing there.

`run` and `test` have short forms, as in cargo itself:

```
cargo aoc r 2017 5
cargo aoc t
```

`test` runs only a part of the tests if parts of their names are given after `-f`:

```
cargo aoc t -f parse               # tests of the current day with `parse` in their names
cargo aoc t 2017 5 -f parse case   # with `parse` or `case`
```

The tool builds the days with cargo, and without optimization, as cargo does by itself; only the libraries the days depend on are always built optimized. `--release` or `-r`, given to any command and at any place, is passed on to cargo, which then builds in release mode:

```
cargo aoc -r                    # run the current day
cargo aoc r 2017 5 --release
cargo aoc t -r -f parse
cargo aoc check -r              # all the days take much longer without it
```

A number that does not fit its type stops a day in release mode too, as it does without optimization: a wrong answer is not printed.

## How a day looks

```rust
use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 15: Chiton", parse, part1, part2)
}

fn parse(input: &str) -> Result<Vec<Vec<u32>>> { ... }

fn part1(cave: &[Vec<u32>]) -> Result<u32> { ... }

fn part2(cave: &[Vec<u32>]) -> Result<u32> { ... }
```

A day gets the text of its input and returns its answers; it reads no files and prints nothing itself. A part that has something to show besides the answer (a picture to be read by eye, a game screen) or needs text typed by a person takes a second parameter, `ctx: &mut Context`, and uses `ctx.show(...)` and `ctx.read_line()`.

## What is where

- `years/yYYYY/src/bin/YYYY-DD.rs` - the days; `years/yYYYY/src/` - code shared by the days of that year.
- `infra/launcher` - runs a day: reads the input file it is given, measures and prints the answers.
- `infra/algo` - types and algorithms shared by the days: points and directions, `Grid`, intervals, `Counter`, `UnweightedGraph`, `search` (bfs, dijkstra), `linear` (systems of linear equations).
- `infra/parsing` - helpers for reading the input; their errors say which line and which piece could not be read. A day may still read its input by hand.
- `xtask` - the `cargo aoc` tool. `xtask/aoc.toml` holds the current day and the settings of the tool; the tool changes the current day there and leaves the rest of the file as it is.
- `input/` - puzzle inputs, `input/aoc2021_15`. They are not in the repository: the author of Advent of Code asks not to share them.
- `output/` - accepted answers, one file per part: `output/aoc2021_15_1`, `output/aoc2021_15_2`.
- `etc/` - local files that are not in the repository: `etc/session`, and `etc/typed/aoc2019_25` with the text a day asks from the keyboard, so that it can be checked without a person.

## Contributing

Contributions are welcome! If you have a more optimized or cleaner solution for any of the challenges feel free to open a pull request. Please make sure to adhere to the Rust coding standards and provide a brief explanation of your changes.

If you find any bugs or issues with the existing solutions, please open an issue in the repository, and I'll try to address it as soon as possible.

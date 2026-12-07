use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run(
        "Day 20: Infinite Elves and Infinite Houses",
        parse,
        part1,
        part2,
    )
}

fn parse(input: &str) -> Result<usize> {
    let presents = input.trim_end();
    presents
        .parse::<usize>()
        .map_err(|_| format!("a number of presents is expected, not `{presents}`").into())
}

fn part1(presents: &usize) -> Result<usize> {
    let mut max_houses = presents / 10;
    let mut gifts = vec![0usize; max_houses];
    let mut elf = 1usize;
    while elf < max_houses {
        for i in (elf..max_houses).step_by(elf) {
            gifts[i] += elf * 10;
            if gifts[i] > *presents {
                max_houses = i;
                break;
            }
        }
        elf += 1;
    }
    gifts
        .iter()
        .position(|&val| val >= *presents)
        .ok_or("no house gets that many presents".into())
}

fn part2(presents: &usize) -> Result<usize> {
    let mut max_houses = presents / 10;
    let mut gifts = vec![0usize; max_houses];
    let mut elf = 1usize;
    while elf < max_houses {
        let max = max_houses.min(50 * elf);
        for i in (elf..max).step_by(elf) {
            gifts[i] += elf * 11;
            if gifts[i] > *presents {
                max_houses = i;
                break;
            }
        }
        elf += 1;
    }
    gifts
        .iter()
        .position(|&val| val >= *presents)
        .ok_or("no house gets that many presents".into())
}

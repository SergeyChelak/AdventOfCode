use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run(
        "Day 1: The Tyranny of the Rocket Equation",
        parse,
        part1,
        part2,
    )
}

type Int = i64;

fn parse(input: &str) -> Result<Vec<Int>> {
    input
        .lines()
        .map(|s| {
            s.parse::<Int>()
                .map_err(|_| format!("unknown mass `{s}`").into())
        })
        .collect()
}

fn part1(masses: &[Int]) -> Result<Int> {
    Ok(masses.iter().map(|x| fuel_amount(*x)).sum::<Int>())
}

fn part2(masses: &[Int]) -> Result<Int> {
    Ok(masses.iter().map(|x| extra_fuel_amount(*x)).sum::<Int>())
}

fn fuel_amount(mass: Int) -> Int {
    // Fuel required to launch a given module is based on its mass.
    // Specifically, to find the fuel required for a module,
    // take its mass, divide by three, round down, and subtract 2.
    mass / 3 - 2
}

fn extra_fuel_amount(mut mass: Int) -> Int {
    let mut amount = 0;
    loop {
        mass = fuel_amount(mass);
        if mass <= 0 {
            break;
        }
        amount += mass;
    }
    amount
}

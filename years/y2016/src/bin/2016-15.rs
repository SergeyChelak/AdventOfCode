use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 15: Timing is Everything", parse, part1, part2)
}

#[derive(Clone)]
struct Disk {
    number: usize,
    phase: usize, // initial position
    positions: usize,
}

impl Disk {
    fn from_str(s: &str) -> Result<Self> {
        let [number, positions, _time, phase]: [usize; 4] = parsing::exact_numbers(s)?;
        if positions == 0 {
            return Err("disk without positions".into());
        }
        Ok(Self {
            number,
            phase,
            positions,
        })
    }

    fn position(&self, time: usize) -> usize {
        (self.phase + self.number + time) % self.positions
    }
}

fn calc_time(disks: &[Disk]) -> usize {
    let mut time = 0usize;
    loop {
        let can_drop = disks.iter().map(|disk| disk.position(time)).sum::<usize>() == 0;
        if can_drop {
            break time;
        }
        time += 1;
    }
}

fn parse(input: &str) -> Result<Vec<Disk>> {
    Ok(parsing::lines_with(input, Disk::from_str)?)
}

fn part1(disks: &[Disk]) -> Result<usize> {
    Ok(calc_time(disks))
}

fn part2(disks: &[Disk]) -> Result<usize> {
    let mut disks = disks.to_vec();
    let disk = Disk {
        number: disks.len() + 1,
        phase: 0,
        positions: 11,
    };
    disks.push(disk);
    Ok(calc_time(&disks))
}

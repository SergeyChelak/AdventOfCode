use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 13: Packet Scanners", parse, part1, part2)
}

#[derive(Clone, Copy, Debug)]
struct LevelParams {
    size: usize,
    ptr: usize,
    is_forward: bool,
}

impl LevelParams {
    fn new() -> Self {
        Self {
            size: 0,
            ptr: 0,
            is_forward: true,
        }
    }

    fn teak(&mut self) {
        if self.size == 0 {
            return;
        }
        if self.is_forward {
            self.ptr += 1;
        } else {
            self.ptr -= 1;
        }
        if self.ptr == 0 {
            self.is_forward = true;
        } else if self.ptr == self.size - 1 {
            self.is_forward = false;
        }
    }

    fn is_on_top(&self) -> bool {
        if self.size == 0 {
            return false;
        }
        self.ptr == 0
    }
}

fn parse(input: &str) -> Result<Vec<(usize, usize)>> {
    let layers = input
        .lines()
        .map(|s| {
            let unknown = || format!("unknown layer `{s}`");
            let (depth, range) = s.split_once(": ").ok_or_else(unknown)?;
            let depth = depth.parse::<usize>().map_err(|_| unknown())?;
            let range = range.parse::<usize>().map_err(|_| unknown())?;
            Ok((depth, range))
        })
        .collect::<Result<Vec<(usize, usize)>>>()?;
    if layers.is_empty() {
        return Err("no layers".into());
    }
    Ok(layers)
}

fn levels(layers: &[(usize, usize)]) -> Vec<LevelParams> {
    let count = layers
        .iter()
        .map(|x| x.0)
        .max()
        .expect("Input shouldn't be empty");
    let mut arr = vec![LevelParams::new(); count + 1];
    layers.iter().for_each(|(idx, size)| {
        arr[*idx].size = *size;
    });
    arr
}

fn part1(layers: &[(usize, usize)]) -> Result<usize> {
    let mut levels = levels(layers);
    let mut severity = 0;
    for i in 0..levels.len() {
        if levels[i].is_on_top() {
            let size = levels[i].size;
            severity += i * size;
        }
        levels.iter_mut().for_each(|param| param.teak());
    }
    Ok(severity)
}

fn part2(layers: &[(usize, usize)]) -> Result<usize> {
    let mut levels = levels(layers);
    let size = levels.len();
    let mut buffer = Vec::new();
    let teak = |arr: &mut Vec<LevelParams>| {
        arr.iter_mut().for_each(|param| param.teak());
    };
    for _ in 0..size {
        buffer.push(levels.clone());
        teak(&mut levels);
    }

    let mut delay = 0;
    loop {
        let sum = buffer
            .iter()
            .enumerate()
            .map(|(idx, params)| if params[idx].is_on_top() { 1 } else { 0 })
            .sum::<usize>();
        if sum == 0 {
            break;
        }
        delay += 1;
        buffer.remove(0);
        buffer.push(levels.clone());
        teak(&mut levels);
    }
    Ok(delay)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example1() -> Result<()> {
        let layers = [(0, 3), (1, 2), (4, 4), (6, 4)];
        assert_eq!(part1(&layers)?, 24);
        Ok(())
    }

    #[test]
    fn example2() -> Result<()> {
        let layers = [(0, 3), (1, 2), (4, 4), (6, 4)];
        assert_eq!(part2(&layers)?, 10);
        Ok(())
    }
}

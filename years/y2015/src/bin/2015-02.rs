use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run(
        "Day 2: I Was Told There Would Be No Math",
        parse,
        part1,
        part2,
    )
}

struct Pack(i32, i32, i32); // l - w - h

impl Pack {
    fn from_string(line: &str) -> Result<Self> {
        let unknown = || format!("unknown pack `{line}`");
        let list: Vec<i32> = line
            .split('x')
            .map(|s| s.parse::<i32>().map_err(|_| unknown()))
            .collect::<std::result::Result<_, _>>()?;
        let [l, w, h, ..] = list[..] else {
            return Err(unknown().into());
        };
        Ok(Self(l, w, h))
    }

    fn wrap_size(&self) -> i32 {
        let sq1 = self.0 * self.1;
        let sq2 = self.1 * self.2;
        let sq3 = self.0 * self.2;
        let extra = sq1.min(sq2).min(sq3);
        2 * (sq1 + sq2 + sq3) + extra
    }

    fn ribbon_len(&self) -> i32 {
        let p1 = self.0 + self.1;
        let p2 = self.1 + self.2;
        let p3 = self.0 + self.2;
        2 * (p1.min(p2).min(p3)) + self.0 * self.1 * self.2
    }
}

fn parse(input: &str) -> Result<Vec<Pack>> {
    input.lines().map(Pack::from_string).collect()
}

fn part1(items: &[Pack]) -> Result<i32> {
    Ok(items.iter().map(|pack| pack.wrap_size()).sum::<i32>())
}

fn part2(items: &[Pack]) -> Result<i32> {
    Ok(items.iter().map(|pack| pack.ribbon_len()).sum::<i32>())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrap_test() {
        let pack = Pack(2, 3, 4);
        assert_eq!(pack.wrap_size(), 58);

        let pack = Pack(1, 1, 10);
        assert_eq!(pack.wrap_size(), 43);
    }

    #[test]
    fn ribbon_test() {
        let pack = Pack(2, 3, 4);
        assert_eq!(pack.ribbon_len(), 34);

        let pack = Pack(1, 1, 10);
        assert_eq!(pack.ribbon_len(), 14);
    }
}

use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 6: Wait For It", parse, part1, part2)
}

type Int = u64;

struct Record {
    time: Int,
    distance: Int,
}

impl Record {
    fn win_options(&self) -> usize {
        (1..self.time)
            .map(|i| i * (self.time - i))
            .filter(|d| *d > self.distance)
            .count()
    }
}

fn parse(input: &str) -> Result<Vec<Record>> {
    //
    // Time:        61     67     75     71
    // Distance:   430   1036   1307   1150
    //
    let mut lines = input.lines();
    let (Some(times), Some(distances)) = (lines.next(), lines.next()) else {
        return Err("two lines are expected: times and distances".into());
    };
    let times = parse_values(times, "Time:")?;
    let distances = parse_values(distances, "Distance:")?;
    if times.len() != distances.len() {
        return Err("a distance is expected for every time".into());
    }
    let records = times
        .into_iter()
        .zip(distances)
        .map(|(time, distance)| Record { time, distance })
        .collect();
    Ok(records)
}

fn parse_values(line: &str, label: &str) -> Result<Vec<Int>> {
    let values = line
        .strip_prefix(label)
        .ok_or_else(|| format!("`{label}` is expected at the start of `{line}`"))?;
    Ok(parsing::words(values)?)
}

fn merged_record(records: &[Record]) -> Result<Record> {
    let join_digit = |arr: &[Int]| -> Result<Int> {
        let digits = arr
            .iter()
            .map(|val| val.to_string())
            .collect::<Vec<_>>()
            .join("");
        digits
            .parse::<Int>()
            .map_err(|_| format!("cannot read `{digits}` as one number").into())
    };
    let time = records.iter().map(|x| x.time).collect::<Vec<_>>();
    let distance = records.iter().map(|x| x.distance).collect::<Vec<_>>();

    Ok(Record {
        time: join_digit(&time)?,
        distance: join_digit(&distance)?,
    })
}

fn part1(records: &[Record]) -> Result<usize> {
    let product = records
        .iter()
        .map(|rec| rec.win_options())
        .filter(|x| *x > 0)
        .product::<usize>();
    Ok(product)
}

fn part2(records: &[Record]) -> Result<usize> {
    Ok(merged_record(records)?.win_options())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex1() -> Result<()> {
        #[rustfmt::skip]
        let records = [
            Record { time: 7, distance: 9 },
            Record { time: 15, distance: 40 },
            Record { time: 30, distance: 200 },
        ];
        assert_eq!(288, part1(&records)?);
        Ok(())
    }

    #[test]
    fn columns_stand_apart_by_several_spaces() -> Result<()> {
        let records = parse("Time:      7  15   30\nDistance:  9  40  200\n")?;
        assert_eq!(part1(&records)?, 288);
        assert_eq!(part2(&records)?, 71503);
        Ok(())
    }
}

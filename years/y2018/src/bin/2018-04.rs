use launcher::{ExitCode, Result};

use std::collections::HashMap;

use chrono::{NaiveDateTime, Timelike};

fn main() -> ExitCode {
    launcher::run("Day 4: Repose Record", parse, part1, part2)
}

enum Event {
    Begin(usize),
    WakeUp(NaiveDateTime),
    Asleep(NaiveDateTime),
}

impl Event {
    fn from_str(s: &str) -> Result<Self> {
        let unknown = || format!("unknown record `{s}`");
        let index = s.find(']').ok_or_else(unknown)?;
        let formatted_date = s.get(1..index).ok_or_else(unknown)?;
        let date = NaiveDateTime::parse_from_str(formatted_date, "%Y-%m-%d %H:%M")
            .map_err(|_| unknown())?;
        let tokens = s[index + 1..].trim().split(' ').collect::<Vec<&str>>();
        match tokens[0] {
            "wakes" => Ok(Self::WakeUp(date)),
            "falls" => Ok(Self::Asleep(date)),
            "Guard" => {
                let id = tokens
                    .get(1)
                    .and_then(|id| id.strip_prefix('#'))
                    .and_then(|id| id.parse::<usize>().ok())
                    .ok_or_else(unknown)?;
                Ok(Self::Begin(id))
            }
            _ => Err(format!("unexpected token `{}`", tokens[0]).into()),
        }
    }
}

type Stat = [usize; 60];

fn parse(input: &str) -> Result<Vec<Event>> {
    let mut records = input.lines().collect::<Vec<_>>();
    records.sort();
    records.into_iter().map(Event::from_str).collect()
}

fn calc_timeline(records: &[Event]) -> Result<HashMap<usize, Stat>> {
    let mut timeline: HashMap<usize, Stat> = HashMap::new();
    let mut guard_id = 0;
    let mut start_asleep: Option<u32> = None;
    for event in records {
        match event {
            Event::Asleep(time) => start_asleep = Some(time.minute()),
            Event::WakeUp(time) => {
                let entry = timeline.entry(guard_id).or_insert([0usize; 60]);
                let start = start_asleep.ok_or("a guard wakes up before falling asleep")? as usize;
                let stop = time.minute() as usize;
                for x in entry.iter_mut().take(stop).skip(start) {
                    *x += 1;
                }
            }
            Event::Begin(id) => guard_id = *id,
        };
    }
    Ok(timeline)
}

fn part1(records: &[Event]) -> Result<usize> {
    let timeline = calc_timeline(records)?;
    let (&id, time) = timeline
        .iter()
        .max_by(|(_, a), (_, b)| {
            let sum_a: usize = a.iter().sum();
            let sum_b: usize = b.iter().sum();
            sum_a.cmp(&sum_b)
        })
        .ok_or("nobody slept")?;
    let best_minute = time
        .iter()
        .enumerate()
        .max_by(|&(_, &a), &(_, &b)| a.cmp(&b))
        .expect("Timeline isn't filled");
    Ok(id * best_minute.0)
}

fn part2(records: &[Event]) -> Result<usize> {
    let timeline = calc_timeline(records)?;
    let (id, minute, _) = timeline
        .iter()
        .map(|(key, stat)| {
            let (minute, max) = stat
                .iter()
                .enumerate()
                .max_by(|(_, x), (_, y)| x.cmp(y))
                .expect("Unreachable");
            (*key, minute, max)
        })
        .max_by(|&(_, _, &a), &(_, _, &b)| a.cmp(&b))
        .ok_or("nobody slept")?;
    Ok(id * minute)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example1() -> Result<()> {
        let records = [
            "[1518-11-01 00:00] Guard #10 begins shift",
            "[1518-11-01 00:05] falls asleep",
            "[1518-11-01 00:25] wakes up",
            "[1518-11-01 00:30] falls asleep",
            "[1518-11-01 00:55] wakes up",
            "[1518-11-01 23:58] Guard #99 begins shift",
            "[1518-11-02 00:40] falls asleep",
            "[1518-11-02 00:50] wakes up",
            "[1518-11-03 00:05] Guard #10 begins shift",
            "[1518-11-03 00:24] falls asleep",
            "[1518-11-03 00:29] wakes up",
            "[1518-11-04 00:02] Guard #99 begins shift",
            "[1518-11-04 00:36] falls asleep",
            "[1518-11-04 00:46] wakes up",
            "[1518-11-05 00:03] Guard #99 begins shift",
            "[1518-11-05 00:45] falls asleep",
            "[1518-11-05 00:55] wakes up",
        ];
        let records = parse(&records.join("\n"))?;
        assert_eq!(part1(&records)?, 240);
        Ok(())
    }
}

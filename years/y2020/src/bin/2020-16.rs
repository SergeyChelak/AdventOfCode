use launcher::{ExitCode, Result};

use std::collections::{HashMap, HashSet};
use std::ops::RangeInclusive;
use std::str::FromStr;

fn main() -> ExitCode {
    launcher::run("Day 16: Ticket Translation", parse, part1, part2)
}

type Int = usize;

struct Field {
    name: String,
    ranges: Vec<RangeInclusive<Int>>,
}

impl FromStr for Field {
    type Err = launcher::Error;

    fn from_str(value: &str) -> Result<Self> {
        let unknown = || format!("unknown field `{value}`");
        let (name, data) = value.split_once(": ").ok_or_else(unknown)?;

        let ranges = data
            .split(" or ")
            .map(|s| {
                let (low, high) = s.split_once('-').ok_or_else(unknown)?;
                let low = low.parse::<Int>().map_err(|_| unknown())?;
                let high = high.parse::<Int>().map_err(|_| unknown())?;
                Ok(low..=high)
            })
            .collect::<Result<Vec<_>>>()?;

        Ok(Self {
            name: name.to_string(),
            ranges,
        })
    }
}

impl Field {
    fn is_matches(&self, value: Int) -> bool {
        self.ranges.iter().any(|r| r.contains(&value))
    }
}

struct Ticket {
    data: Vec<Int>,
}

impl FromStr for Ticket {
    type Err = launcher::Error;

    fn from_str(value: &str) -> Result<Self> {
        let data = value
            .split(',')
            .map(|x| {
                x.trim()
                    .parse::<Int>()
                    .map_err(|_| format!("ticket data must be integers: {value}"))
            })
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(Self { data })
    }
}

impl Ticket {
    fn error_rate(&self, fields: &[Field]) -> Int {
        self.data
            .iter()
            .filter(|val| !fields.iter().any(|f| f.is_matches(**val)))
            .sum()
    }

    fn is_valid(&self, fields: &[Field]) -> bool {
        self.data
            .iter()
            .all(|val| fields.iter().any(|f| f.is_matches(*val)))
    }
}

fn field_sequence_reduce<'l>(fields: &'l [Field], tickets: &[&Ticket]) -> HashMap<usize, &'l str> {
    let mut aligned = HashMap::new();
    let mut in_use = HashSet::new();
    let positions = fields.len();
    let mut alive = true;
    while alive {
        alive = false;
        let mut candidate: Option<&str> = None;
        for col in 0..positions {
            if aligned.contains_key(&col) {
                continue;
            }
            'field: for field in fields.iter() {
                let name = field.name.as_str();
                if in_use.contains(&name) {
                    continue;
                }
                for ticket in tickets.iter() {
                    let val = ticket.data[col];
                    if !field.is_matches(val) {
                        continue 'field;
                    }
                }
                if candidate.is_some() {
                    candidate = None;
                    break;
                }
                candidate = Some(name);
            }
            let Some(candidate) = candidate else {
                continue;
            };
            in_use.insert(candidate);
            aligned.insert(col, candidate);
            alive = true;
            break;
        }
    }
    aligned
}

struct Notes {
    fields: Vec<Field>,
    my_ticket: Ticket,
    nearby_tickets: Vec<Ticket>,
}

fn parse(input: &str) -> Result<Notes> {
    let blocks = input.split("\n\n").collect::<Vec<_>>();
    if blocks.len() != 3 {
        return Err("three blocks are expected: fields, your ticket and nearby tickets".into());
    }

    let fields = blocks[0]
        .split('\n')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(str::parse)
        .collect::<Result<Vec<Field>>>()?;

    let my_ticket = {
        let (_, data) = blocks[1]
            .split_once('\n')
            .ok_or("no values of your ticket")?;
        data.parse::<Ticket>()?
    };

    let nearby_tickets = blocks[2]
        .split('\n')
        .skip(1)
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(str::parse)
        .collect::<Result<Vec<Ticket>>>()?;

    let has_all_fields = |ticket: &Ticket| ticket.data.len() == fields.len();
    if !has_all_fields(&my_ticket) || !nearby_tickets.iter().all(has_all_fields) {
        return Err("a ticket must have a value for every field".into());
    }

    Ok(Notes {
        fields,
        my_ticket,
        nearby_tickets,
    })
}

fn part1(notes: &Notes) -> Result<Int> {
    let error_rate = notes
        .nearby_tickets
        .iter()
        .map(|t| t.error_rate(&notes.fields))
        .sum::<Int>();
    Ok(error_rate)
}

fn part2(notes: &Notes) -> Result<Int> {
    let mut valid_tickets = notes
        .nearby_tickets
        .iter()
        .filter(|t| t.is_valid(&notes.fields))
        .collect::<Vec<_>>();

    valid_tickets.push(&notes.my_ticket);

    assert_eq!(notes.fields.len(), notes.my_ticket.data.len());
    let aligned = field_sequence_reduce(&notes.fields, &valid_tickets);

    let product = aligned
        .into_iter()
        .filter(|(_, v)| v.starts_with("departure"))
        .map(|(idx, _)| notes.my_ticket.data[idx])
        .product::<Int>();
    Ok(product)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case1() -> Result<()> {
        let input = "class: 1-3 or 5-7
        row: 6-11 or 33-44
        seat: 13-40 or 45-50

        your ticket:
        7,1,14

        nearby tickets:
        7,3,47
        40,4,50
        55,2,20
        38,6,12";
        let notes = parse(input)?;
        assert_eq!(part1(&notes)?, 71);
        Ok(())
    }
}

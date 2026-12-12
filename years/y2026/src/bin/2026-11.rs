use std::collections::BTreeSet;

use algo::Interval;
use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 11: Sprawling Warehouse", parse, part1, part2)
}

type Input = Vec<Instruction>;
type Output = Int;

fn parse(input: &str) -> Result<Input> {
    input
        .lines()
        .map(Instruction::try_from)
        .map(|result| result.map_err(Into::into))
        .collect()
}

fn part1(input: &Input) -> Result<Output> {
    let result = input.iter().fold(2026, |acc, instr| instr.calc(acc));
    Ok(result)
}

fn part2(input: &Input) -> Result<Count> {
    let item = 2026;
    let reach = item + input.iter().map(|instr| instr.value.abs()).sum::<Int>();
    let ids = vec![(Interval::new(-reach, reach), 1)];
    let items = input.iter().fold(ids, |counts, instr| {
        let pieces = counts
            .into_iter()
            .flat_map(|(range, count)| {
                instr
                    .calc_range(range)
                    .into_iter()
                    .map(move |range| (range, count))
            })
            .collect::<Vec<_>>();
        overlay(&pieces)
    });
    let count = items
        .iter()
        .filter(|(range, _)| range.contains(&item))
        .map(|(_, count)| count)
        .sum();
    Ok(count)
}

fn overlay(pieces: &[(Interval<Int>, Count)]) -> Vec<(Interval<Int>, Count)> {
    let cuts = pieces
        .iter()
        .flat_map(|(range, _)| [range.start, range.end + 1])
        .collect::<BTreeSet<_>>();
    cuts.iter()
        .zip(cuts.iter().skip(1))
        .map(|(&start, &next)| Interval::new(start, next - 1))
        .map(|range| {
            let count = pieces
                .iter()
                .filter(|(piece, _)| piece.contains(&range.start))
                .map(|(_, count)| count)
                .sum();
            (range, count)
        })
        .filter(|&(_, count)| count > 0)
        .collect()
}

type Int = i64;
type Count = u64;

#[derive(Debug, PartialEq, Eq)]
enum Compare {
    Less,
    Greater,
}

#[derive(Debug, PartialEq, Eq)]
enum Operation {
    Add,
    Sub,
}

#[derive(Debug, PartialEq, Eq)]
struct Condition {
    compare: Compare,
    value: Int,
}

#[derive(Debug, PartialEq, Eq)]
struct Instruction {
    value: Int,
    operation: Operation,
    condition: Option<Condition>,
}

impl TryFrom<&str> for Instruction {
    type Error = String;

    fn try_from(value: &str) -> std::prelude::v1::Result<Self, Self::Error> {
        let tokens = value.split_whitespace().collect::<Vec<_>>();

        let has_condition = value.contains("if acc");
        let has_less_than = value.contains("<");

        let parse = |tokens: &[&str],
                     value_idx: usize,
                     cmp_index: usize|
         -> std::prelude::v1::Result<(Int, Option<Condition>), Self::Error> {
            let value = tokens[value_idx]
                .parse::<Int>()
                .map_err(|_| "Failed to parse value")?;

            let condition = if has_condition {
                let compare_value = tokens[cmp_index]
                    .parse::<Int>()
                    .map_err(|_| "Failed to parse cmp")?;
                let compare_action = if has_less_than {
                    Compare::Less
                } else {
                    Compare::Greater
                };
                Some(Condition {
                    value: compare_value,
                    compare: compare_action,
                })
            } else {
                None
            };

            Ok((value, condition))
        };

        let (value, operation, condition) = if tokens[3] == "+" {
            let (value, condition) = parse(&tokens, 4, 8)?;
            (value, Operation::Add, condition)
        } else {
            let (value, condition) = parse(&tokens, 2, 8)?;
            (value, Operation::Sub, condition)
        };
        Ok(Instruction {
            value,
            operation,
            condition,
        })
    }
}

impl Instruction {
    fn calc(&self, input: Int) -> Int {
        if let Some(condition) = &self.condition {
            let result = match condition.compare {
                Compare::Greater => input > condition.value,
                Compare::Less => input < condition.value,
            };
            if !result {
                return input;
            }
        }

        match self.operation {
            Operation::Add => input + self.value,
            Operation::Sub => self.value - input,
        }
    }

    fn calc_range(&self, range: Interval<Int>) -> Vec<Interval<Int>> {
        let last_below = match &self.condition {
            Some(condition) if condition.compare == Compare::Less => condition.value - 1,
            Some(condition) => condition.value,
            None => range.end,
        };
        [
            Interval::new(range.start, range.end.min(last_below)),
            Interval::new(range.start.max(last_below + 1), range.end),
        ]
        .into_iter()
        .filter(|side| !side.is_empty())
        .map(|side| Interval::between(self.calc(side.start), self.calc(side.end)))
        .collect()
    }
}

#[cfg(test)]
mod tests {
    use crate::Compare::{Greater, Less};

    use super::*;

    #[test]
    fn example2() {
        let input = parse(
            "acc = acc + 48 if acc < 460
        acc = 1538 - acc
        acc = 2109 - acc if acc > 1055
        acc = acc + 513
        acc = acc + -8 if acc > 1554
        acc = 3937 - acc
        acc = 4773 - acc if acc > 2385
        acc = acc + 1 if acc > 2380
        acc = 4765 - acc if acc < 2382
        acc = acc + -1 if acc < 2384
        acc = 4769 - acc if acc < 2385
        acc = acc + -359",
        )
        .unwrap();
        let value = part2(&input).unwrap();
        assert_eq!(40, value);
    }

    #[test]
    fn range_calc() {
        assert_eq!(
            add_if_less(48, 460).calc_range(Interval::new(400, 500)),
            vec![Interval::new(448, 507), Interval::new(460, 500)]
        );
        assert_eq!(
            sub_if_greater(2109, 1055).calc_range(Interval::new(1031, 1078)),
            vec![Interval::new(1031, 1055), Interval::new(1031, 1053)]
        );
        assert_eq!(
            sub(1538).calc_range(Interval::new(460, 507)),
            vec![Interval::new(1031, 1078)]
        );
    }

    #[test]
    fn overlay_adds_counts() {
        assert_eq!(
            overlay(&[(Interval::new(448, 507), 1), (Interval::new(460, 500), 1)]),
            vec![
                (Interval::new(448, 459), 1),
                (Interval::new(460, 500), 2),
                (Interval::new(501, 507), 1)
            ]
        );
        assert_eq!(
            overlay(&[(Interval::new(1, 2), 3), (Interval::new(5, 6), 4)]),
            vec![(Interval::new(1, 2), 3), (Interval::new(5, 6), 4)]
        );
    }

    #[test]
    fn instruction_parse() {
        assert_eq!(
            Instruction::try_from("acc = acc + 1890786932").unwrap(),
            add(1890786932)
        );

        assert_eq!(
            Instruction::try_from("acc = 9569594162273 - acc").unwrap(),
            sub(9569594162273)
        );

        assert_eq!(
            Instruction::try_from("acc = 9944583803748 - acc if acc > 4395950335917").unwrap(),
            sub_if_greater(9944583803748, 4395950335917)
        );

        assert_eq!(
            Instruction::try_from("acc = -616806430851 - acc if acc < -321898531581").unwrap(),
            sub_if_less(-616806430851, -321898531581)
        );

        assert_eq!(
            Instruction::try_from("acc = acc + 7923185136729 if acc > -97382741377903").unwrap(),
            add_if_greater(7923185136729, -97382741377903)
        );

        assert_eq!(
            Instruction::try_from("acc = acc + -566457826713 if acc < 12273426738506").unwrap(),
            add_if_less(-566457826713, 12273426738506)
        );
    }

    fn add(value: Int) -> Instruction {
        Instruction {
            value,
            operation: Operation::Add,
            condition: None,
        }
    }

    fn add_if_greater(value: Int, cmp: Int) -> Instruction {
        Instruction {
            value,
            operation: Operation::Add,
            condition: Some(Condition {
                compare: Greater,
                value: cmp,
            }),
        }
    }

    fn add_if_less(value: Int, cmp: Int) -> Instruction {
        Instruction {
            value,
            operation: Operation::Add,
            condition: Some(Condition {
                compare: Less,
                value: cmp,
            }),
        }
    }

    fn sub(value: Int) -> Instruction {
        Instruction {
            value,
            operation: Operation::Sub,
            condition: None,
        }
    }

    fn sub_if_greater(value: Int, cmp: Int) -> Instruction {
        Instruction {
            value,
            operation: Operation::Sub,
            condition: Some(Condition {
                compare: Greater,
                value: cmp,
            }),
        }
    }

    fn sub_if_less(value: Int, cmp: Int) -> Instruction {
        Instruction {
            value,
            operation: Operation::Sub,
            condition: Some(Condition {
                compare: Less,
                value: cmp,
            }),
        }
    }
}

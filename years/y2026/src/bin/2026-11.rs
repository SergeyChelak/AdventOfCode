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

fn part2(_input: &Input) -> Result<Output> {
    Err("not solved yet".into())
}

type Int = i64;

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
}

#[cfg(test)]
mod tests {
    use crate::Compare::{Greater, Less};

    use super::*;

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

use launcher::{ExitCode, Result};

use serde_json::{Map, Value, from_str};

fn main() -> ExitCode {
    launcher::run("Day 12: JSAbacusFramework.io", parse, part1, part2)
}

type Json = Map<String, Value>;

fn sum_in_object(json: &Json, skip: &str) -> i64 {
    let skip_count = json.iter().map(|(_, v)| v).filter(|v| *v == skip).count();
    if skip_count == 0 {
        json.iter()
            .fold(0, |acc, (_, value)| acc + sum_in_value(value, skip))
    } else {
        0
    }
}

fn sum_in_value(value: &Value, skip: &str) -> i64 {
    match value {
        Value::Number(number) => number.as_i64().unwrap_or(0),
        Value::Object(map) => sum_in_object(map, skip),
        Value::Array(items) => items.iter().fold(0, |acc, v| acc + sum_in_value(v, skip)),
        _ => 0,
    }
}

fn parse(input: &str) -> Result<Json> {
    Ok(from_str(input)?)
}

fn part1(json: &Json) -> Result<i64> {
    Ok(sum_in_object(json, ""))
}

fn part2(json: &Json) -> Result<i64> {
    Ok(sum_in_object(json, "red"))
}

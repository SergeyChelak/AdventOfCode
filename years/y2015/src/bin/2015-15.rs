use launcher::{ExitCode, Result};

use std::str::FromStr;

fn main() -> ExitCode {
    launcher::run("Day 15: Science for Hungry People", parse, part1, part2)
}

struct Ingredient {
    components: Vec<i32>,
}

impl FromStr for Ingredient {
    type Err = launcher::Error;

    fn from_str(s: &str) -> Result<Self> {
        let unknown = || format!("unknown ingredient `{s}`");
        let elems = s.split(": ").collect::<Vec<&str>>();
        let elems = elems
            .get(1)
            .ok_or_else(unknown)?
            .split(", ")
            .collect::<Vec<&str>>();
        let values = elems
            .iter()
            .map(|item| {
                let props = item.split(' ').collect::<Vec<&str>>();
                let value = props.get(1).ok_or_else(unknown)?;
                Ok(value.parse::<i32>().map_err(|_| unknown())?)
            })
            .collect::<Result<Vec<i32>>>()?;
        // the four properties of a cookie and the calories are taken by their index
        if values.len() < 5 {
            return Err(unknown().into());
        }
        Ok(Self { components: values })
    }
}

fn scores(amount: &[usize], ingredients: &[Ingredient], fields: &[usize]) -> i64 {
    let mut result = 1i64;
    for field in fields {
        let value = amount
            .iter()
            .zip(ingredients.iter().map(|i| i.components[*field]))
            .map(|(a, v)| *a as i32 * v)
            .sum::<i32>();
        if value > 0 {
            result *= value as i64;
        } else {
            return 0;
        }
    }
    result
}

struct IndexSumIterator {
    target: usize,
    size: usize,
    sp: usize, // stack pointer
    stack_idx: Vec<usize>,
    stack_sum: Vec<usize>,
    items: Vec<usize>,
}

impl IndexSumIterator {
    pub fn new(target: usize, size: usize) -> Self {
        Self {
            target,
            size,
            sp: 0,
            stack_idx: vec![1; size + 1],
            stack_sum: vec![0; size + 1],
            items: vec![0usize; size],
        }
    }
}

impl Iterator for IndexSumIterator {
    type Item = Vec<usize>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.target < self.size {
            return None;
        }
        loop {
            if self.sp == self.size {
                if self.stack_sum[self.sp] == self.target {
                    self.sp -= 1;
                    return Some(self.items.clone());
                }
                self.sp -= 1;
            } else {
                let max =
                    self.target as isize - self.stack_sum[self.sp] as isize - self.size as isize
                        + self.sp as isize
                        + 1;
                if self.stack_idx[self.sp] as isize <= max {
                    self.items[self.sp] = self.stack_idx[self.sp];
                    self.stack_idx[self.sp + 1] = 1;
                    self.stack_sum[self.sp + 1] = self.stack_idx[self.sp] + self.stack_sum[self.sp];
                    self.stack_idx[self.sp] += 1;
                    self.sp += 1;
                } else if self.sp == 0 {
                    return None;
                } else {
                    self.sp -= 1;
                }
            }
        }
    }
}

fn parse(input: &str) -> Result<Vec<Ingredient>> {
    let ingredients = input
        .lines()
        .map(str::parse)
        .collect::<Result<Vec<Ingredient>>>()?;
    if ingredients.is_empty() {
        return Err("no ingredients".into());
    }
    Ok(ingredients)
}

fn part1(ingredients: &[Ingredient]) -> Result<i64> {
    let size = ingredients.len();
    let fields = vec![0usize, 1, 2, 3];
    let best = IndexSumIterator::new(100, size).fold(0, |acc, counters| {
        let val = scores(&counters, ingredients, &fields);
        acc.max(val)
    });
    Ok(best)
}

fn part2(ingredients: &[Ingredient]) -> Result<i64> {
    let size = ingredients.len();
    let fields = vec![0usize, 1, 2, 3];
    let best = IndexSumIterator::new(100, size).fold(0, |acc, counters| {
        let cals = scores(&counters, ingredients, &[4]);
        if cals == 500 {
            let val = scores(&counters, ingredients, &fields);
            acc.max(val)
        } else {
            acc
        }
    });
    Ok(best)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ingredient_parse() -> Result<()> {
        let str = "Sugar: capacity 3, durability 1, flavor 0, texture -3, calories 2";
        let item = str.parse::<Ingredient>()?;
        assert_eq!(item.components[0], 3);
        assert_eq!(item.components[1], 1);
        assert_eq!(item.components[2], 0);
        assert_eq!(item.components[3], -3);
        assert_eq!(item.components[4], 2);
        Ok(())
    }

    #[test]
    fn calc_scores() -> Result<()> {
        let i1 = "Butterscotch: capacity -1, durability -2, flavor 6, texture 3, calories 8"
            .parse::<Ingredient>()?;
        let i2 = "Cinnamon: capacity 2, durability 3, flavor -2, texture -1, calories 3"
            .parse::<Ingredient>()?;
        assert_eq!(scores(&[44, 56], &[i1, i2], &[0, 1, 2, 3]), 62842880);
        Ok(())
    }
}

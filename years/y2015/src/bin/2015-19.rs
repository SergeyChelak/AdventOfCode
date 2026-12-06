use launcher::{ExitCode, Result};

use std::collections::HashSet;

fn main() -> ExitCode {
    launcher::run("Day 19: Medicine for Rudolph", parse, part1, part2)
}

struct Replacement {
    value: String,
    substitute: String,
}

impl Replacement {
    fn from_str(s: &str) -> Result<Self> {
        let unknown = || format!("unknown replacement `{s}`");
        let pair = s.split_once(" => ").ok_or_else(unknown)?;
        // part 2 looks for the substitutes in the molecule, and an empty one is found forever
        if pair.1.is_empty() {
            return Err(unknown().into());
        }
        Ok(Self {
            value: pair.0.to_string(),
            substitute: pair.1.to_string(),
        })
    }

    fn inversed(&self) -> Self {
        Self {
            value: self.substitute.clone(),
            substitute: self.value.clone(),
        }
    }
}

struct Plant {
    molecule: String,
    replacement: Vec<Replacement>,
}

fn parse(input: &str) -> Result<Plant> {
    let lines = input.lines().collect::<Vec<&str>>();
    let index = lines
        .iter()
        .position(|elem| elem.is_empty())
        .ok_or("no empty line between replacements and the molecule")?;
    let replacement = lines[..index]
        .iter()
        .map(|elem| Replacement::from_str(elem))
        .collect::<Result<Vec<Replacement>>>()?;
    let molecule = lines[lines.len() - 1].to_string();
    Ok(Plant {
        molecule,
        replacement,
    })
}

fn collect_replacements(molecule: &str, repl: &Replacement, into: &mut HashSet<String>) {
    for (pos, _) in molecule.match_indices(&repl.value) {
        let modified =
            molecule[..pos].to_string() + &repl.substitute + &molecule[(pos + repl.value.len())..];
        into.insert(modified);
    }
}

fn find_fewest_steps(plant: &Plant) -> usize {
    let repl = plant
        .replacement
        .iter()
        .map(|r| r.inversed())
        .collect::<Vec<Replacement>>();
    let mut count = 0usize;
    let mut mol = plant.molecule.clone();
    let mut has_next = true;
    while has_next {
        has_next = false;
        for r in &repl {
            if let Some(pos) = mol.find(&r.value) {
                mol = mol[..pos].to_string() + &r.substitute + &mol[(pos + r.value.len())..];
                count += 1;
                has_next = true;
            }
        }
    }
    count
}

fn part1(plant: &Plant) -> Result<usize> {
    let mut variants = HashSet::new();
    for r in &plant.replacement {
        collect_replacements(&plant.molecule, r, &mut variants);
    }
    Ok(variants.len())
}

fn part2(plant: &Plant) -> Result<usize> {
    Ok(find_fewest_steps(plant))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search() -> Result<()> {
        let repl = ["e => H", "e => O", "H => HO", "H => OH", "O => HH"]
            .iter()
            .map(|&s| s.to_string())
            .map(|s| Replacement::from_str(&s))
            .collect::<Result<Vec<Replacement>>>()?;
        let plant = Plant {
            replacement: repl,
            molecule: "HOHOHO".to_string(),
        };
        let steps = find_fewest_steps(&plant);
        assert_eq!(steps, 6);
        Ok(())
    }
}

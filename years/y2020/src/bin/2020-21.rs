use launcher::{ExitCode, Result};

use std::collections::{HashMap, HashSet};
use std::str::FromStr;

fn main() -> ExitCode {
    launcher::run("Day 21: Allergen Assessment", parse, part1, part2)
}

type Component = String;
type ComponentStore = HashSet<Component>;

#[derive(Debug, Clone)]
struct Food {
    ingredients: ComponentStore,
    allergens: ComponentStore,
}

impl Food {
    fn remove(&mut self, ingredient: &str, allergens: &ComponentStore) {
        if !self.ingredients.remove(ingredient) {
            return;
        }

        for allergen in allergens {
            if self.allergens.remove(allergen) {
                break;
            }
        }
    }

    fn intersection(&self, other: &Self) -> Self {
        let intersect = |f: &ComponentStore, s: &ComponentStore| -> ComponentStore {
            f.intersection(s).cloned().collect::<ComponentStore>()
        };
        let ingredients = intersect(&self.ingredients, &other.ingredients);
        let allergens = intersect(&self.allergens, &other.allergens);
        Self {
            ingredients,
            allergens,
        }
    }

    fn has_ingredients(&self) -> bool {
        !self.ingredients.is_empty()
    }

    fn is_only_ingredient(&self) -> bool {
        self.ingredients.len() == 1
    }

    fn has_allergens(&self) -> bool {
        !self.allergens.is_empty()
    }

    fn any_ingredient(&self) -> Option<Component> {
        self.ingredients.iter().next().cloned()
    }

    fn simplified(&self) -> Result<Self> {
        let allergens = self
            .allergens
            .iter()
            .map(|s| {
                if let Some(x) = s.strip_prefix("contains ") {
                    x
                } else {
                    s.as_str()
                }
            })
            .map(|s| s.to_string())
            .collect::<ComponentStore>();
        if self.allergens.len() != allergens.len() {
            return Err("an allergen is listed twice for a food".into());
        }
        Ok(Self {
            ingredients: self.ingredients.clone(),
            allergens,
        })
    }
}

impl FromStr for Food {
    type Err = launcher::Error;

    fn from_str(value: &str) -> Result<Self> {
        let unknown = || format!("unknown food `{value}`");
        let (part1, part2) = value.split_once(" (").ok_or_else(unknown)?;
        let ingredients = part1
            .split(' ')
            .map(|s| s.trim())
            .map(|s| s.to_string())
            .collect::<ComponentStore>();

        let part2 = part2.trim();
        let allergens = part2
            .strip_suffix(')')
            .ok_or_else(unknown)?
            .split(", ")
            .map(|s| s.to_string())
            .collect::<ComponentStore>();

        Ok(Self {
            ingredients,
            allergens,
        })
    }
}

fn parse(input: &str) -> Result<Vec<Food>> {
    input.lines().map(str::parse).collect()
}

fn simplified_input(foods: &[Food]) -> Result<Vec<Food>> {
    foods
        .iter()
        .map(|f| f.simplified())
        .collect::<Result<Vec<_>>>()
}

fn solve(foods: &[Food]) -> Result<(Vec<Food>, HashMap<Component, Component>)> {
    let mut allergens = HashMap::<String, String>::new();
    let mut food = simplified_input(foods)?;

    let unresolved = |all_food: &[Food], seen: &HashSet<usize>| -> Option<usize> {
        all_food
            .iter()
            .enumerate()
            .find(|(idx, f)| !seen.contains(idx) && f.has_ingredients() && f.has_allergens())
            .map(|x| x.0)
    };

    let mut seen = HashSet::<usize>::new();

    while let Some(idx) = unresolved(&food, &seen) {
        seen.insert(idx);
        let mut candidate: Option<(String, ComponentStore)> = None;

        let mut f = food[idx].clone();
        for other in food.iter() {
            let next = f.intersection(other);
            match (next.has_ingredients(), next.has_allergens()) {
                (true, true) if next.is_only_ingredient() => {
                    candidate = Some((
                        next.any_ingredient()
                            .expect("Not expected to be reachable: no ingredient"),
                        next.allergens,
                    ));
                    break;
                }
                (true, true) => {
                    f = next;
                }
                _ => {
                    continue;
                }
            }
        }

        let Some(candidate) = candidate else {
            continue;
        };

        if candidate.1.len() != 1 {
            return Err(format!("no single allergen for ingredient `{}`", candidate.0).into());
        }
        for allergen in &candidate.1 {
            allergens.insert(candidate.0.clone(), allergen.clone());
        }

        seen.clear();
        food.iter_mut()
            .for_each(|elem| elem.remove(&candidate.0, &candidate.1));
    }

    Ok((food, allergens))
}

fn part1(foods: &[Food]) -> Result<usize> {
    let (safe_food, _) = solve(foods)?;
    Ok(safe_food.iter().map(|f| f.ingredients.len()).sum::<usize>())
}

fn part2(foods: &[Food]) -> Result<String> {
    let (_, allergens) = solve(foods)?;
    let mut arr = allergens.iter().collect::<Vec<_>>();
    arr.sort_by_key(|x| x.1);

    let dangerous = arr
        .iter()
        .map(|x| x.0.clone())
        .collect::<Vec<_>>()
        .join(",");
    Ok(dangerous)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case1() -> Result<()> {
        assert_eq!(part1(&example()?)?, 5);
        Ok(())
    }

    fn example() -> Result<Vec<Food>> {
        let lines = [
            "mxmxvkd kfcds sqjhc nhms (contains dairy, fish)",
            "trh fvjkl sbzzf mxmxvkd (contains dairy)",
            "sqjhc fvjkl (contains soy)",
            "sqjhc mxmxvkd sbzzf (contains fish)",
        ];
        parse(&lines.join("\n"))
    }

    #[test]
    fn parse_food() -> Result<()> {
        let s = "mxmxvkd kfcds sqjhc nhms (contains dairy, fish)";
        let food = s.parse::<Food>()?;

        let components =
            |arr: &[&str]| -> ComponentStore { arr.iter().map(|s| s.to_string()).collect() };

        assert_eq!(
            food.ingredients,
            components(&["mxmxvkd", "kfcds", "sqjhc", "nhms"])
        );

        assert_eq!(food.allergens, components(&["contains dairy", "fish"]));
        Ok(())
    }
}

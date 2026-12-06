use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 16: Aunt Sue", parse, part1, part2)
}

struct Profile {
    title: String,
    children: Option<i32>,
    cats: Option<i32>,
    samoyeds: Option<i32>,
    pomeranians: Option<i32>,
    akitas: Option<i32>,
    vizslas: Option<i32>,
    goldfish: Option<i32>,
    trees: Option<i32>,
    cars: Option<i32>,
    perfumes: Option<i32>,
}

impl Profile {
    pub fn default(title: &str) -> Self {
        Self {
            title: title.to_string(),
            children: None,
            cats: None,
            samoyeds: None,
            pomeranians: None,
            akitas: None,
            vizslas: None,
            goldfish: None,
            trees: None,
            cars: None,
            perfumes: None,
        }
    }

    pub fn from_str(s: &str) -> Result<Self> {
        let tokens = s
            .split_once(": ")
            .ok_or_else(|| format!("separator not found in `{s}`"))?;
        let mut profile = Profile::default(tokens.0);
        let tokens = tokens.1.split(", ").collect::<Vec<&str>>();
        for token in tokens {
            let pair = token.split(": ").collect::<Vec<&str>>();
            if pair.len() < 2 {
                return Err(format!("unknown property `{token}`").into());
            }
            let property = pair[0];
            let value = pair[1].parse::<i32>().ok();
            match property {
                "children" => profile.children = value,
                "cats" => profile.cats = value,
                "samoyeds" => profile.samoyeds = value,
                "pomeranians" => profile.pomeranians = value,
                "akitas" => profile.akitas = value,
                "vizslas" => profile.vizslas = value,
                "goldfish" => profile.goldfish = value,
                "trees" => profile.trees = value,
                "cars" => profile.cars = value,
                "perfumes" => profile.perfumes = value,
                _ => return Err(format!("unexpected property name `{property}`").into()),
            }
        }
        Ok(profile)
    }

    pub fn sender() -> Self {
        Self {
            title: String::from("Sender"),
            children: Some(3),
            cats: Some(7),
            samoyeds: Some(2),
            pomeranians: Some(3),
            akitas: Some(0),
            vizslas: Some(0),
            goldfish: Some(5),
            trees: Some(3),
            cars: Some(2),
            perfumes: Some(1),
        }
    }

    pub fn diff(&self, other: &Self) -> i32 {
        let mut result = 0;
        for (a, b) in self.prop_values().iter().zip(other.prop_values()) {
            match (a, b) {
                (Some(v1), Some(v2)) => {
                    if *v1 != v2 {
                        return i32::MAX;
                    }
                }
                (Some(_), None) => result += 1,
                _ => return i32::MAX,
            }
        }
        result
    }

    pub fn fuzzy_diff(&self, other: &Self) -> i32 {
        let mut result = 0;
        for (idx, (a, b)) in self
            .prop_values()
            .iter()
            .zip(other.prop_values())
            .enumerate()
        {
            match (a, b) {
                (Some(v1), Some(v2)) if matches!(idx, 1 | 7) => {
                    if v2 <= *v1 {
                        return i32::MAX;
                    }
                }
                (Some(v1), Some(v2)) if matches!(idx, 3 | 6) => {
                    if v2 >= *v1 {
                        return i32::MAX;
                    }
                }
                (Some(v1), Some(v2)) => {
                    if *v1 != v2 {
                        return i32::MAX;
                    }
                }
                (Some(_), None) => result += 1,
                _ => return i32::MAX,
            }
        }
        result
    }

    fn prop_values(&self) -> Vec<Option<i32>> {
        vec![
            self.children,    // 0
            self.cats,        // 1
            self.samoyeds,    // 2
            self.pomeranians, // 3
            self.akitas,      // 4
            self.vizslas,     // 5
            self.goldfish,    // 6
            self.trees,       // 7
            self.cars,        // 8
            self.perfumes,    // 9
        ]
    }
}

struct Aunts {
    profiles: Vec<Profile>,
    sender: Profile,
}

fn parse(input: &str) -> Result<Aunts> {
    let profiles = input
        .lines()
        .map(Profile::from_str)
        .collect::<Result<Vec<Profile>>>()?;
    Ok(Aunts {
        profiles,
        sender: Profile::sender(),
    })
}

fn find_best(aunts: &Aunts, comparator: &dyn Fn(&Profile, &Profile) -> i32) -> Result<String> {
    let mut min = i32::MAX;
    let mut best = String::from("");
    for profile in &aunts.profiles {
        let diff = comparator(&aunts.sender, profile);
        if diff < min {
            min = diff;
            best = profile.title.clone();
        }
    }
    if min == i32::MAX {
        return Err("no aunt fits the sender".into());
    }
    Ok(best)
}

fn part1(aunts: &Aunts) -> Result<String> {
    find_best(aunts, &Profile::diff)
}

fn part2(aunts: &Aunts) -> Result<String> {
    find_best(aunts, &Profile::fuzzy_diff)
}

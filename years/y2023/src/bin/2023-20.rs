use algo::UnweightedGraph;
use launcher::{ExitCode, Result};
use num_integer::lcm;

use std::collections::{HashMap, VecDeque};

fn main() -> ExitCode {
    launcher::run("Day 20: Pulse Propagation", parse, part1, part2)
}

const MODULE_BROADCAST: &str = "broadcaster";
const SENDER_BUTTON: &str = "button";

#[derive(Clone, Copy)]
enum Pulse {
    High,
    Low,
}

// input/output mapping; a module sends its pulse to the outputs in the order they are listed
type Link = UnweightedGraph<String>;
type Inputs = HashMap<String, Pulse>;

#[derive(Clone)]
enum Module {
    FlipFlop(bool),
    Conjunction(Inputs),
    Broadcast,
}

struct ModuleSystem {
    outputs: Link,
    modules: HashMap<String, Module>,
}

impl ModuleSystem {
    fn new(outputs: Link, modules: HashMap<String, Module>) -> Self {
        Self { outputs, modules }
    }

    fn perform(&mut self, callback: &mut dyn FnMut(&str, &str, &Pulse)) {
        let mut queue = VecDeque::from([(SENDER_BUTTON, MODULE_BROADCAST, Pulse::Low)]);
        while let Some((sender, current, pulse)) = queue.pop_front() {
            callback(sender, current, &pulse);
            let Some(module) = self.modules.get(current) else {
                continue;
            };
            let Some(output) = self.outputs.neighbors(current) else {
                continue;
            };
            match module {
                Module::Broadcast => {
                    for next in output {
                        queue.push_back((current, next, pulse));
                    }
                }
                Module::FlipFlop(is_active) => {
                    if matches!(pulse, Pulse::Low) {
                        let value = if *is_active { Pulse::Low } else { Pulse::High };
                        for next in output {
                            queue.push_back((current, next, value));
                        }
                        self.modules
                            .insert(current.to_string(), Module::FlipFlop(!*is_active));
                    }
                }
                Module::Conjunction(inputs) => {
                    let mut tmp = inputs.clone();
                    tmp.insert(sender.to_string(), pulse);
                    let value = if tmp.values().all(|x| matches!(x, Pulse::High)) {
                        Pulse::Low
                    } else {
                        Pulse::High
                    };
                    for next in output {
                        queue.push_back((current, next, value));
                    }
                    self.modules
                        .insert(current.to_string(), Module::Conjunction(tmp));
                }
            }
        }
    }
}

struct Configuration {
    outputs: Link,
    modules: HashMap<String, Module>,
}

fn parse(input: &str) -> Result<Configuration> {
    let mut inputs = Link::new();
    let mut outputs = Link::new();
    let mut conjunction = Vec::new();
    let mut flip_flop = Vec::new();
    for line in input.lines() {
        let unknown = || format!("unknown module `{line}`");
        let (module, dest) = line.split_once(" -> ").ok_or_else(unknown)?;
        let name = if module == MODULE_BROADCAST {
            module
        } else {
            module.get(1..).ok_or_else(unknown)?
        };
        if module.starts_with('%') {
            flip_flop.push(name.to_string());
        } else if module.starts_with('&') {
            conjunction.push(name.to_string());
        }
        for dest_name in dest.split(", ") {
            inputs.add_directed_edge(dest_name.to_string(), name.to_string());
            outputs.add_directed_edge(name.to_string(), dest_name.to_string());
        }
    }
    if outputs
        .neighbors(MODULE_BROADCAST)
        .is_none_or(|dests| dests.is_empty())
    {
        return Err("no broadcaster module".into());
    }

    let mut modules: HashMap<String, Module> = HashMap::new();
    modules.insert(MODULE_BROADCAST.to_string(), Module::Broadcast);

    for module in flip_flop {
        modules.insert(module, Module::FlipFlop(false));
    }

    for module in conjunction {
        let inp = inputs
            .neighbors(&module)
            .filter(|sources| !sources.is_empty())
            .ok_or_else(|| format!("conjunction `{module}` has no inputs"))?
            .iter()
            .map(|x| (x.clone(), Pulse::Low))
            .collect::<HashMap<_, _>>();
        modules.insert(module, Module::Conjunction(inp));
    }
    Ok(Configuration { outputs, modules })
}

fn part1(configuration: &Configuration) -> Result<usize> {
    let mut system =
        ModuleSystem::new(configuration.outputs.clone(), configuration.modules.clone());
    let (mut high_count, mut low_count) = (0, 0);
    let mut callback = |_: &str, _: &str, pulse: &Pulse| {
        if matches!(pulse, Pulse::High) {
            high_count += 1;
        } else {
            low_count += 1;
        }
    };
    for _ in 0..1000 {
        system.perform(&mut callback);
    }
    Ok(high_count * low_count)
}

fn part2(configuration: &Configuration) -> Result<usize> {
    let mut target: Option<String> = None;
    for (name, output) in configuration.outputs.iter() {
        if output.contains("rx") {
            if target.is_some() {
                return Err("several modules send pulses to rx".into());
            }
            target = Some(name.clone());
        }
    }
    let target = target.ok_or("no module sends pulses to rx")?;
    let Some(gate) = configuration.modules.get(&target) else {
        return Err(format!("module `{target}` not found").into());
    };
    let Module::Conjunction(inputs) = gate else {
        return Err(format!("module `{target}` is not a conjunction").into());
    };
    let inputs = inputs.keys().map(|s| s.to_string()).collect::<Vec<_>>();
    let mut cycle = 0usize;
    let mut seen = HashMap::new();
    let mut system =
        ModuleSystem::new(configuration.outputs.clone(), configuration.modules.clone());
    loop {
        cycle += 1;
        let mut callback = |sender: &str, current: &str, pulse: &Pulse| {
            if current == target && matches!(pulse, Pulse::High) && !seen.contains_key(sender) {
                seen.insert(sender.to_string(), cycle);
            }
        };
        system.perform(&mut callback);

        if seen.len() == inputs.len() {
            return Ok(seen.values().fold(1, |acc, x| lcm(acc, *x)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex1_1() -> Result<()> {
        let lines = [
            "broadcaster -> a, b, c",
            "%a -> b",
            "%b -> c",
            "%c -> inv",
            "&inv -> a",
        ];
        let configuration = parse(&lines.join("\n"))?;
        assert_eq!(part1(&configuration)?, 32000000);
        Ok(())
    }

    #[test]
    fn ex1_2() -> Result<()> {
        let lines = [
            "broadcaster -> a",
            "%a -> inv, con",
            "&inv -> b",
            "%b -> con",
            "&con -> output",
        ];
        let configuration = parse(&lines.join("\n"))?;
        assert_eq!(part1(&configuration)?, 11687500);
        Ok(())
    }
}

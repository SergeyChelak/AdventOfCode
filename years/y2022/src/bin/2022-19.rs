use launcher::{ExitCode, Result};

use std::collections::HashMap;
use std::str::FromStr;

fn main() -> ExitCode {
    launcher::run("Day 19: Not Enough Minerals", parse, part1, part2)
}

type Int = i32;

struct RobotCost {
    ore: Int,
    clay: Int,
    obsidian: Int,
}

struct Blueprint {
    id: Int,
    ore_robot_cost: RobotCost,
    clay_robot_cost: RobotCost,
    obsidian_robot_cost: RobotCost,
    geode_robot_cost: RobotCost,
}

fn parse(data: &str) -> Result<Vec<Blueprint>> {
    Ok(parsing::lines(data)?)
}

fn part1(blueprints: &[Blueprint]) -> Result<Int> {
    let sum = blueprints.iter().map(|b| b.quality_level(24)).sum::<Int>();
    Ok(sum)
}

fn part2(blueprints: &[Blueprint]) -> Result<Int> {
    let product = blueprints
        .iter()
        .take(3)
        .map(|b| b.simulate_geode_open(32))
        .product::<Int>();
    Ok(product)
}

#[derive(Clone, Copy, Hash, PartialEq, Eq)]
struct State {
    ore: Int,
    clay: Int,
    obsidian: Int,
    geodes: Int,
    ore_robots: Int,
    clay_robots: Int,
    obsidian_robots: Int,
    geode_robots: Int,
    time_left: Int,
}

impl Blueprint {
    fn simulate_geode_open(&self, time: usize) -> Int {
        let initial_state = State {
            ore: 0,
            clay: 0,
            obsidian: 0,
            geodes: 0,
            ore_robots: 1,
            clay_robots: 0,
            obsidian_robots: 0,
            geode_robots: 0,
            time_left: time as Int,
        };

        let mut memo = HashMap::new();
        let mut max_geodes = 0;

        // The maximum amount of any resource we could possibly spend in one minute
        let max_ore_cost = [
            self.ore_robot_cost.ore,
            self.clay_robot_cost.ore,
            self.obsidian_robot_cost.ore,
            self.geode_robot_cost.ore,
        ]
        .into_iter()
        .max()
        .unwrap();

        self.dfs(initial_state, max_ore_cost, &mut max_geodes, &mut memo);
        max_geodes
    }

    fn dfs(
        &self,
        mut state: State,
        max_ore: Int,
        max_geodes: &mut Int,
        memo: &mut HashMap<State, Int>,
    ) {
        // 1. Resource Capping (Normalization)
        // If we have more robots than the max cost of a resource, we don't need more.
        // If we have more resource than we could possibly spend in remaining time, cap it.
        state.ore = state
            .ore
            .min(state.time_left * max_ore - state.ore_robots * (state.time_left - 1));
        state.clay = state.clay.min(
            state.time_left * self.obsidian_robot_cost.clay
                - state.clay_robots * (state.time_left - 1),
        );
        state.obsidian = state.obsidian.min(
            state.time_left * self.geode_robot_cost.obsidian
                - state.obsidian_robots * (state.time_left - 1),
        );

        // 2. Check Memo
        if let Some(&best) = memo.get(&state)
            && best >= state.geodes
        {
            return;
        }
        memo.insert(state, state.geodes);

        // 3. Update Global Best
        *max_geodes = (*max_geodes).max(state.geodes);

        if state.time_left == 0 {
            return;
        }

        // 4. Theoretical Max Pruning (Greedy Upper Bound)
        let t = state.time_left;
        let potential = state.geodes + (state.geode_robots * t) + (t * (t - 1) / 2);
        if potential <= *max_geodes {
            return;
        }

        // 5. Branching Logic (Prioritize higher-tier robots)

        // BUILD GEODE ROBOT
        if state.ore >= self.geode_robot_cost.ore
            && state.obsidian >= self.geode_robot_cost.obsidian
        {
            let mut next = state;
            next.time_left -= 1;
            next.ore = state.ore + state.ore_robots - self.geode_robot_cost.ore;
            next.obsidian = state.obsidian + state.obsidian_robots - self.geode_robot_cost.obsidian;
            next.clay += state.clay_robots;
            next.geodes += state.geode_robots;
            next.geode_robots += 1;
            self.dfs(next, max_ore, max_geodes, memo);
            return; // Greedy Optimization: If you can build a geode robot, don't consider other paths
        }

        // BUILD OBSIDIAN ROBOT
        if state.obsidian_robots < self.geode_robot_cost.obsidian
            && state.ore >= self.obsidian_robot_cost.ore
            && state.clay >= self.obsidian_robot_cost.clay
        {
            let mut next = state;
            next.time_left -= 1;
            next.ore = state.ore + state.ore_robots - self.obsidian_robot_cost.ore;
            next.clay = state.clay + state.clay_robots - self.obsidian_robot_cost.clay;
            next.obsidian += state.obsidian_robots;
            next.geodes += state.geode_robots;
            next.obsidian_robots += 1;
            self.dfs(next, max_ore, max_geodes, memo);
        }

        // BUILD CLAY ROBOT
        if state.clay_robots < self.obsidian_robot_cost.clay
            && state.ore >= self.clay_robot_cost.ore
        {
            let mut next = state;
            next.time_left -= 1;
            next.ore = state.ore + state.ore_robots - self.clay_robot_cost.ore;
            next.clay += state.clay_robots;
            next.obsidian += state.obsidian_robots;
            next.geodes += state.geode_robots;
            next.clay_robots += 1;
            self.dfs(next, max_ore, max_geodes, memo);
        }

        // BUILD ORE ROBOT
        if state.ore_robots < max_ore && state.ore >= self.ore_robot_cost.ore {
            let mut next = state;
            next.time_left -= 1;
            next.ore = state.ore + state.ore_robots - self.ore_robot_cost.ore;
            next.clay += state.clay_robots;
            next.obsidian += state.obsidian_robots;
            next.geodes += state.geode_robots;
            next.ore_robots += 1;
            self.dfs(next, max_ore, max_geodes, memo);
        }

        // DO NOTHING (Wait)
        // Only sensible if we didn't build a Geode robot
        let mut next = state;
        next.time_left -= 1;
        next.ore += state.ore_robots;
        next.clay += state.clay_robots;
        next.obsidian += state.obsidian_robots;
        next.geodes += state.geode_robots;
        self.dfs(next, max_ore, max_geodes, memo);
    }

    fn quality_level(&self, time: usize) -> Int {
        self.id * self.simulate_geode_open(time)
    }
}

impl FromStr for Blueprint {
    type Err = launcher::Error;

    fn from_str(value: &str) -> Result<Self> {
        let (id, robot_costs) = parsing::pair(value, ": ")?;
        let id = id
            .strip_prefix("Blueprint ")
            .ok_or("a blueprint begins with its number")?;

        let robot_costs: [RobotCost; 4] = parsing::list(robot_costs, ". ")?
            .try_into()
            .map_err(|_| "a blueprint has the costs of four robots")?;
        let [
            ore_robot_cost,
            clay_robot_cost,
            obsidian_robot_cost,
            geode_robot_cost,
        ] = robot_costs;

        Ok(Self {
            id: parsing::value(id)?,
            ore_robot_cost,
            clay_robot_cost,
            obsidian_robot_cost,
            geode_robot_cost,
        })
    }
}

impl FromStr for RobotCost {
    type Err = launcher::Error;

    fn from_str(value: &str) -> Result<Self> {
        let (_, costs) = parsing::pair(value, " costs ")?;
        let mut cost = Self {
            ore: 0,
            clay: 0,
            obsidian: 0,
        };
        for resource_cost in costs.trim_end_matches('.').split(" and ") {
            let (amount, resource) = parsing::pair(resource_cost, ' ')?;
            let amount = parsing::value(amount)?;
            match resource {
                "ore" => cost.ore = amount,
                "clay" => cost.clay = amount,
                "obsidian" => cost.obsidian = amount,
                _ => return Err(format!("unknown resource `{resource}`").into()),
            }
        }
        Ok(cost)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_1() -> Result<()> {
        assert_eq!(part1(&example()?)?, 33);
        Ok(())
    }

    fn example() -> Result<Vec<Blueprint>> {
        let lines = [
            "Blueprint 1: Each ore robot costs 4 ore. Each clay robot costs 2 ore. Each obsidian robot costs 3 ore and 14 clay. Each geode robot costs 2 ore and 7 obsidian.",
            "Blueprint 2: Each ore robot costs 2 ore. Each clay robot costs 3 ore. Each obsidian robot costs 3 ore and 8 clay. Each geode robot costs 3 ore and 12 obsidian.",
        ];
        parse(&lines.join("\n"))
    }
}

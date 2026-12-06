use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 24: Electromagnetic Moat", parse, part1, part2)
}

enum JoinPort {
    A,
    B,
}

#[derive(Default, Copy, Clone)]
struct BridgeParams {
    strength: i32,
    length: usize,
}

struct Component {
    port_a: i32,
    port_b: i32,
}

impl Component {
    fn from_str(s: &str) -> Result<Self> {
        let unknown = || format!("unknown component `{s}`");
        let (port_a, port_b) = s.split_once('/').ok_or_else(unknown)?;
        let port_a = port_a.parse::<i32>().map_err(|_| unknown())?;
        let port_b = port_b.parse::<i32>().map_err(|_| unknown())?;
        Ok(Self { port_a, port_b })
    }

    fn join_port(&self, pins: i32) -> Option<JoinPort> {
        if self.port_a == pins {
            Some(JoinPort::A)
        } else if self.port_b == pins {
            Some(JoinPort::B)
        } else {
            None
        }
    }

    fn get_opposite_value(&self, port: JoinPort) -> i32 {
        match port {
            JoinPort::A => self.port_b,
            JoinPort::B => self.port_a,
        }
    }
}

fn parse(input: &str) -> Result<Vec<Component>> {
    input.lines().map(Component::from_str).collect()
}

fn find_max_strength(
    components: &[Component],
    indices: &mut Vec<usize>,
    params: &mut BridgeParams,
    pin_count: i32,
    criteria: &dyn Fn(&BridgeParams, &[usize]) -> BridgeParams,
) {
    for (i, comp) in components.iter().enumerate() {
        if indices.contains(&i) {
            continue;
        }
        if let Some(port) = comp.join_port(pin_count) {
            indices.push(i);
            let pins = comp.get_opposite_value(port);
            find_max_strength(components, indices, params, pins, criteria);
            indices.pop();
        }
    }
    *params = criteria(params, indices);
}

fn calc_strength(components: &[Component], indices: &[usize]) -> i32 {
    indices
        .iter()
        .map(|x| &components[*x])
        .map(|x| x.port_a + x.port_b)
        .sum::<i32>()
}

fn part1(components: &[Component]) -> Result<i32> {
    let mut params = BridgeParams::default();
    find_max_strength(
        components,
        &mut Vec::new(),
        &mut params,
        0,
        &|p, indices| {
            let strength = calc_strength(components, indices);
            BridgeParams {
                strength: strength.max(p.strength),
                ..*p
            }
        },
    );
    Ok(params.strength)
}

fn part2(components: &[Component]) -> Result<i32> {
    let mut params = BridgeParams::default();
    find_max_strength(
        components,
        &mut Vec::new(),
        &mut params,
        0,
        &|p, indices| {
            let length = indices.len();
            let strength = calc_strength(components, indices);
            if length >= p.length && strength > p.strength {
                BridgeParams { strength, length }
            } else {
                *p
            }
        },
    );
    Ok(params.strength)
}

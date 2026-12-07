use launcher::{ExitCode, Result};

use std::collections::HashMap;

fn main() -> ExitCode {
    launcher::run("Day 10: Balance Bots", parse, part1, part2)
}

#[derive(Clone, Copy)]
struct Bot {
    number: usize,
    low_dest: Receiver,
    high_dest: Receiver,
}

#[derive(Debug, Clone, Copy)]
struct Destination {
    receiver: Receiver,
    chip_id: usize,
}

#[derive(Debug, Clone, Copy)]
enum Receiver {
    Bot(usize),
    Output(usize),
}

impl Receiver {
    fn new(type_str: &str, value: &str) -> Result<Self> {
        let id = value
            .parse::<usize>()
            .map_err(|_| format!("receiver id `{value}` should be integer"))?;
        match type_str {
            "bot" => Ok(Self::Bot(id)),
            "output" => Ok(Self::Output(id)),
            _ => Err(format!("unexpected receiver type `{type_str}`").into()),
        }
    }
}

struct Conveyor {
    input: Vec<Destination>,
    instructions: HashMap<usize, Bot>,
    values: HashMap<usize, Vec<usize>>,
    stack: Vec<Destination>,
    output: HashMap<usize, Vec<usize>>,
}

impl Conveyor {
    fn new(input: &[Destination], bot_instr: &[Bot]) -> Self {
        let mut map = HashMap::new();
        bot_instr.iter().for_each(|inst| {
            map.insert(inst.number, *inst);
        });
        Self {
            input: input.to_vec(),
            instructions: map,
            values: HashMap::new(),
            stack: vec![],
            output: HashMap::new(),
        }
    }

    fn run(&mut self, breaker: &dyn Fn(usize, usize) -> bool) -> Result<Option<usize>> {
        for inp in &self.input {
            self.stack.push(*inp);
            while let Some(dest) = self.stack.pop() {
                match dest.receiver {
                    Receiver::Bot(bot_id) => {
                        let data = self.values.entry(bot_id).or_default();
                        data.push(dest.chip_id);
                        if data.len() == 2 {
                            let (a, b) = (data[0], data[1]);
                            let (low, high) = (a.min(b), a.max(b));
                            if breaker(low, high) {
                                return Ok(Some(bot_id));
                            }
                            let instr = self
                                .instructions
                                .get(&bot_id)
                                .ok_or_else(|| format!("no instruction for bot {bot_id}"))?;
                            self.stack.push(Destination {
                                chip_id: low,
                                receiver: instr.low_dest,
                            });
                            self.stack.push(Destination {
                                chip_id: high,
                                receiver: instr.high_dest,
                            });
                            data.clear();
                        }
                    }
                    Receiver::Output(out_id) => {
                        self.output.entry(out_id).or_default().push(dest.chip_id);
                    }
                }
            }
        }
        Ok(None)
    }
}

struct Factory {
    input: Vec<Destination>,
    bot_instr: Vec<Bot>,
}

fn parse(data: &str) -> Result<Factory> {
    let mut input = Vec::new();
    let mut bots = Vec::new();
    for line in data.lines() {
        let tokens = line.split(' ').collect::<Vec<&str>>();
        match tokens[0] {
            "value" => {
                let inp = parse_input(&tokens)?;
                input.push(inp);
            }
            "bot" => {
                let bot = parse_bot(&tokens)?;
                bots.push(bot);
            }
            _ => return Err(format!("unexpected token `{}`", tokens[0]).into()),
        }
    }
    Ok(Factory {
        input,
        bot_instr: bots,
    })
}

fn parse_input(tokens: &[&str]) -> Result<Destination> {
    let unknown = || format!("unknown instruction `{}`", tokens.join(" "));
    if tokens.len() < 2 {
        return Err(unknown().into());
    }
    let chip_id = tokens[1].parse::<usize>().map_err(|_| unknown())?;
    let bot_id = tokens[tokens.len() - 1]
        .parse::<usize>()
        .map_err(|_| unknown())?;
    Ok(Destination {
        receiver: Receiver::Bot(bot_id),
        chip_id,
    })
}

fn parse_bot(tokens: &[&str]) -> Result<Bot> {
    let unknown = || format!("unknown instruction `{}`", tokens.join(" "));
    if tokens.len() < 12 {
        return Err(unknown().into());
    }
    let number = tokens[1].parse::<usize>().map_err(|_| unknown())?;
    let low_dest = Receiver::new(tokens[5], tokens[6])?;
    let high_dest = Receiver::new(tokens[10], tokens[11])?;
    Ok(Bot {
        number,
        low_dest,
        high_dest,
    })
}

fn part1(factory: &Factory) -> Result<usize> {
    let mut conv = Conveyor::new(&factory.input, &factory.bot_instr);
    conv.run(&|low, high| low == 17 && high == 61)?
        .ok_or("no bot compares chips 17 and 61".into())
}

fn part2(factory: &Factory) -> Result<usize> {
    let mut conv = Conveyor::new(&factory.input, &factory.bot_instr);
    conv.run(&|_, _| false)?;
    (0usize..3)
        .map(|key| {
            conv.output
                .get(&key)
                .and_then(|chips| chips.first())
                .ok_or_else(|| format!("no chip in output {key}").into())
        })
        .product::<Result<usize>>()
}

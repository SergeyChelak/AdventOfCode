use launcher::{Context, ExitCode, Result};
use y2019::intcode_computer::{ExecutionStatus, Int, IntcodeComputer, Memory, parse_program};

fn main() -> ExitCode {
    launcher::run("Day 21: Springdroid Adventure", parse, part1, part2)
}

fn parse(input: &str) -> Result<Memory> {
    Ok(parse_program(input))
}

fn run_code<T: AsRef<str>>(
    program: &[Int],
    code: &[T],
    show_log: bool,
    ctx: &mut Context,
) -> Result<Option<Int>> {
    let mut computer = IntcodeComputer::with_memory(program);
    let code = code
        .iter()
        .map(|x| x.as_ref())
        .collect::<Vec<_>>()
        .join("\n");
    computer.push_input_str(&code);
    computer.push_input(10);
    let status = computer.run();
    if !matches!(status, ExecutionStatus::Halted) {
        return Err(format!("unexpected execution status: {status:?}").into());
    }
    let output = computer.sink_outputs();

    let Some(value) = output
        .last()
        .and_then(|&x| if x > 255 { Some(x) } else { None })
    else {
        if show_log {
            let text = output
                .into_iter()
                .map(|val| val as u8 as char)
                .collect::<String>();
            ctx.show(text);
        }
        return Ok(None);
    };
    Ok(Some(value))
}

fn part1(program: &[Int], ctx: &mut Context) -> Result<Int> {
    #[rustfmt::skip]
    let Some(result) = run_code(
        program,
        &[
            "NOT A J",
            "NOT B T",
            "OR T J",
            "NOT C T",
            "OR T J",
            "AND D J",
            "WALK",
        ],
        true,
        ctx,
    )? else {
        return Err("the springdroid reported no hull damage".into());
    };
    Ok(result)
}

fn part2(program: &[Int], ctx: &mut Context) -> Result<Int> {
    #[rustfmt::skip]
    let Some(result) = run_code(
        program,
        &[
            "NOT A J",
            "NOT B T",
            "OR T J",
            "NOT C T",
            "OR T J",
            "AND D J",
            "AND E T",
            "OR H T",
            "AND T J",
            "RUN",
        ],
        true,
        ctx,
    )? else {
        return Err("the springdroid reported no hull damage".into());
    };
    Ok(result)
}

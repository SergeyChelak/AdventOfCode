use super::solution::{PuzzleFactory, PuzzleFactoryMethod};

// day 23, the only user left here, does not read every operation
#[allow(dead_code)]
#[path = "../../years/y2017/src/vm_utils.rs"]
mod vm_utils;

mod day_19;
use day_19::*;

mod day_20;
use day_20::*;

mod day_21;
use day_21::*;

mod day_22;
use day_22::*;

mod day_23;
use day_23::*;

mod day_24;
use day_24::*;

mod day_25;
use day_25::*;

pub fn puzzle_factory_2017() -> PuzzleFactory {
    let producers: Vec<&'static PuzzleFactoryMethod> = vec![
        &|| Ok(Box::new(AoC2017_19::new()?)),
        &|| Ok(Box::new(AoC2017_20::new()?)),
        &|| Ok(Box::new(AoC2017_21::new()?)),
        &|| Ok(Box::new(AoC2017_22::new()?)),
        &|| Ok(Box::new(AoC2017_23::new()?)),
        &|| Ok(Box::new(AoC2017_24::new()?)),
        &|| Ok(Box::new(AoC2017_25::new()?)),
    ];
    PuzzleFactory::new(2017, producers)
}

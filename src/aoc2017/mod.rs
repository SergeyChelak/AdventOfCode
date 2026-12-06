use super::solution::{PuzzleFactory, PuzzleFactoryMethod};

mod day_24;
use day_24::*;

mod day_25;
use day_25::*;

pub fn puzzle_factory_2017() -> PuzzleFactory {
    let producers: Vec<&'static PuzzleFactoryMethod> = vec![
        &|| Ok(Box::new(AoC2017_24::new()?)),
        &|| Ok(Box::new(AoC2017_25::new()?)),
    ];
    PuzzleFactory::new(2017, producers)
}

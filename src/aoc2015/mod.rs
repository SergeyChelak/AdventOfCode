use super::solution::{PuzzleFactory, PuzzleFactoryMethod};

mod day_25;
use day_25::*;

pub fn puzzle_factory_2015() -> PuzzleFactory {
    let producers: Vec<&'static PuzzleFactoryMethod> = vec![
        &|| Ok(Box::new(AoC2015_25::new()?)),
    ];
    PuzzleFactory::new(2015, producers)
}

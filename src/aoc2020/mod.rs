use super::solution::{PuzzleFactory, PuzzleFactoryMethod};

// GENERATOR_MARKER: DAY_MOD_USE

pub fn puzzle_factory_2020() -> PuzzleFactory {
    let producers: Vec<&'static PuzzleFactoryMethod> = vec![
        // GENERATOR_MARKER: FACTORY_DAY
    ];
    PuzzleFactory::new(2020, producers)
}
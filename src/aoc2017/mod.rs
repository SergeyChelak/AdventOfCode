use super::solution::{PuzzleFactory, PuzzleFactoryMethod};

pub fn puzzle_factory_2017() -> PuzzleFactory {
    let producers: Vec<&'static PuzzleFactoryMethod> = vec![
    ];
    PuzzleFactory::new(2017, producers)
}

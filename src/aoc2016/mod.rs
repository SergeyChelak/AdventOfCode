use super::solution::{PuzzleFactory, PuzzleFactoryMethod};

pub fn puzzle_factory_2016() -> PuzzleFactory {
    let producers: Vec<&'static PuzzleFactoryMethod> = vec![
    ];
    PuzzleFactory::new(2016, producers)
}

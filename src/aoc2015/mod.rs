use super::solution::{PuzzleFactory, PuzzleFactoryMethod};

pub fn puzzle_factory_2015() -> PuzzleFactory {
    let producers: Vec<&'static PuzzleFactoryMethod> = vec![
    ];
    PuzzleFactory::new(2015, producers)
}

use super::solution::{PuzzleFactory, PuzzleFactoryMethod};

pub fn puzzle_factory_2024() -> PuzzleFactory {
    let producers: Vec<&'static PuzzleFactoryMethod> = vec![
    ];
    PuzzleFactory::new(2024, producers)
}

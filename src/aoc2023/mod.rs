use super::solution::{PuzzleFactory, PuzzleFactoryMethod};

pub fn puzzle_factory_2023() -> PuzzleFactory {
    let producers: Vec<&'static PuzzleFactoryMethod> = vec![
    ];
    PuzzleFactory::new(2023, producers)
}

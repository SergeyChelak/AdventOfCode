use super::solution::{PuzzleFactory, PuzzleFactoryMethod};

pub fn puzzle_factory_2019() -> PuzzleFactory {
    let producers: Vec<&'static PuzzleFactoryMethod> = vec![
    ];
    PuzzleFactory::new(2019, producers)
}

use super::solution::{PuzzleFactory, PuzzleFactoryMethod};

pub fn puzzle_factory_2018() -> PuzzleFactory {
    let producers: Vec<&'static PuzzleFactoryMethod> = vec![
    ];
    PuzzleFactory::new(2018, producers)
}

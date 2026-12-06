use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 3: No Matter How You Slice It", parse, part1, part2)
}

type Int = usize;

struct Rect {
    width: Int,
    height: Int,
}

impl Rect {
    fn from_str(s: &str) -> Result<Self> {
        let unknown = || format!("unknown rect dimensions `{s}`");
        let (width, height) = s.split_once('x').ok_or_else(unknown)?;
        let width = width.parse::<Int>().map_err(|_| unknown())?;
        let height = height.parse::<Int>().map_err(|_| unknown())?;
        Ok(Self { width, height })
    }
}

struct Origin {
    left: Int,
    top: Int,
}

impl Origin {
    fn from_str(s: &str) -> Result<Self> {
        let unknown = || format!("unknown origin `{s}`");
        let (left, top) = s
            .strip_suffix(':')
            .and_then(|s| s.split_once(','))
            .ok_or_else(unknown)?;
        let left = left.parse::<Int>().map_err(|_| unknown())?;
        let top = top.parse::<Int>().map_err(|_| unknown())?;
        Ok(Self { left, top })
    }
}

struct Claim {
    rect: Rect,
    origin: Origin,
}

impl Claim {
    fn from_str(s: &str) -> Result<Self> {
        let tokens = s.split(' ').collect::<Vec<&str>>();
        let [_, _, origin, rect, ..] = tokens[..] else {
            return Err(format!("unknown claim `{s}`").into());
        };
        let origin = Origin::from_str(origin)?;
        let rect = Rect::from_str(rect)?;
        let fits = |start: Int, length: Int| {
            start
                .checked_add(length)
                .is_some_and(|end| end <= SQUARE_SIZE)
        };
        if !fits(origin.left, rect.width) || !fits(origin.top, rect.height) {
            return Err(format!("claim `{s}` is out of the fabric").into());
        }
        Ok(Self { origin, rect })
    }
}

const SQUARE_SIZE: usize = 1000;
/// Number of claims per square inch; only 0, 1 and "more" matter, so the count saturates.
type Square = Vec<[u8; SQUARE_SIZE]>;

fn parse(input: &str) -> Result<Vec<Claim>> {
    input.lines().map(Claim::from_str).collect()
}

#[allow(clippy::needless_range_loop)]
fn fill_square(claims: &[Claim]) -> Square {
    let mut square = vec![[0u8; SQUARE_SIZE]; SQUARE_SIZE];
    claims.iter().for_each(|claim| {
        let top = claim.origin.top;
        let left = claim.origin.left;
        for i in top..top + claim.rect.height {
            for j in left..left + claim.rect.width {
                square[i][j] = square[i][j].saturating_add(1);
            }
        }
    });
    square
}

fn part1(claims: &[Claim]) -> Result<usize> {
    let overlapped = fill_square(claims)
        .iter()
        .map(|row| row.iter().filter(|&x| *x > 1).count())
        .sum::<usize>();
    Ok(overlapped)
}

#[allow(clippy::needless_range_loop)]
fn part2(claims: &[Claim]) -> Result<usize> {
    let square = fill_square(claims);
    let id = claims
        .iter()
        .enumerate()
        .find(|(_, claim)| {
            let top = claim.origin.top;
            let left = claim.origin.left;
            for i in top..top + claim.rect.height {
                for j in left..left + claim.rect.width {
                    if square[i][j] != 1 {
                        return false;
                    }
                }
            }
            true
        })
        .map(|(i, _)| i + 1)
        .ok_or("no claim without an overlap")?;
    Ok(id)
}

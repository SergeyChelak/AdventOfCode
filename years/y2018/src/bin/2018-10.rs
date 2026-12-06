use algo::{Bounds, Point2d, bounds, normalize_with_bounds, remove_first_and_last};
use launcher::{Context, ExitCode, NoAnswer, Result};

fn main() -> ExitCode {
    launcher::run("Day 10: The Stars Align", parse, part1, part2)
}

type PointElem = Point2d<i32>;

#[derive(Clone, Copy)]
struct Point {
    position: PointElem,
    speed: PointElem,
}

impl Point {
    fn from_str(s: &str) -> Result<Self> {
        let idx = s
            .find("velocity")
            .ok_or_else(|| format!("velocity parameter is not found in `{s}`"))?;
        let position = Self::parse_parameter_value(&s[..idx])?;
        let speed = Self::parse_parameter_value(&s[idx..])?;
        Ok(Self { position, speed })
    }

    fn parse_parameter_value(s: &str) -> Result<PointElem> {
        let mut s = s
            .trim()
            .split_once('=')
            .ok_or_else(|| format!("'=' not found in `{s}`"))?
            .1;
        s = remove_first_and_last(s);
        Ok(PointElem::parse_csv(s)?)
    }
}

fn parse(input: &str) -> Result<Vec<Point>> {
    let points = input
        .lines()
        .map(Point::from_str)
        .collect::<Result<Vec<Point>>>()?;
    if points.is_empty() {
        return Err("no points of light".into());
    }
    Ok(points)
}

/// Returns the second the message appears at and shows the message to the viewer, if any.
fn wait_for_message(points: &[Point], viewer: Option<&mut Context>) -> usize {
    let mut data = points.to_vec();
    let mut min_square = usize::MAX;
    let mut time = 0;
    loop {
        let points = data.iter().map(|x| x.position).collect::<Vec<PointElem>>();
        let bounds = bounds(&points).expect("Bounds input is empty");
        let size = bounds.size();
        let square = size.x as usize * size.y as usize;
        if square > min_square {
            time -= 1;
            if let Some(ctx) = viewer {
                data.iter_mut().for_each(|elem| {
                    elem.position = elem.position.sub(&elem.speed);
                });
                let points = data.iter().map(|x| x.position).collect::<Vec<PointElem>>();
                ctx.show(picture(&points, &bounds));
            }
            break;
        }
        min_square = min_square.min(square);
        data.iter_mut().for_each(|elem| {
            elem.position = elem.position.add(&elem.speed);
        });
        time += 1;
    }
    time
}

fn part1(points: &[Point], ctx: &mut Context) -> Result<NoAnswer> {
    wait_for_message(points, Some(ctx));
    Ok(NoAnswer)
}

fn part2(points: &[Point]) -> Result<usize> {
    Ok(wait_for_message(points, None))
}

fn picture(points: &[PointElem], bounds: &Bounds<i32>) -> String {
    let size = bounds.size().add(&PointElem { x: 1, y: 1 });
    let cols = size.x as usize;
    let rows = size.y as usize;
    let mut matrix = vec![vec![0; cols]; rows];
    let points = normalize_with_bounds(points, bounds);
    points.iter().for_each(|p| {
        let x = p.x as usize;
        let y = p.y as usize;
        matrix[y][x] = 1;
    });
    let lines = matrix.iter().map(|y| {
        y.iter()
            .map(|val| if *val == 1 { '#' } else { ' ' })
            .collect::<String>()
    });
    lines.collect::<Vec<_>>().join("\n")
}

use launcher::{ExitCode, Result};

use regex::Regex;

fn main() -> ExitCode {
    launcher::run("Day 9: Explosives in Cyberspace", parse, part1, part2)
}

fn parse(input: &str) -> Result<Vec<String>> {
    Ok(input.lines().map(str::to_string).collect())
}

fn part1(lines: &[String]) -> Result<usize> {
    decoded_len(lines, &decompressed_len_v1)
}

fn part2(lines: &[String]) -> Result<usize> {
    decoded_len(lines, &decompressed_len_v2)
}

fn decoded_len(lines: &[String], decoder: &dyn Fn(&str) -> Result<usize>) -> Result<usize> {
    lines.iter().map(|s| decoder(s)).sum::<Result<usize>>()
}

fn decompressed_len_v2(s: &str) -> Result<usize> {
    decompressed(s, true)
}

fn decompressed_len_v1(s: &str) -> Result<usize> {
    decompressed(s, false)
}

fn decompressed(s: &str, parse_inner: bool) -> Result<usize> {
    let regex = Regex::new(r"[(]\d*[x]\d*[)]").expect("regex format should be valid");
    let mut result = 0;
    let mut rest = s;
    while let Some(reg_match) = regex.find(rest) {
        result += reg_match.start();
        let marker = &rest[reg_match.start()..reg_match.end()];
        let (count, reps) = parse_marker(marker)?;
        let too_long = || format!("marker `{marker}` covers more than the rest of the line");
        let len = if parse_inner {
            let inner = rest
                .get(reg_match.end()..reg_match.end() + count)
                .ok_or_else(too_long)?;
            decompressed(inner, parse_inner)?
        } else {
            count
        };
        result += len * reps;
        rest = rest.get(reg_match.end() + count..).ok_or_else(too_long)?;
    }
    result += rest.len();
    Ok(result)
}

fn parse_marker(marker: &str) -> Result<(usize, usize)> {
    let unknown = || format!("unknown marker `{marker}`");
    let (count, reps) = &marker[1..marker.len() - 1]
        .split_once('x')
        .ok_or_else(unknown)?;
    let count = count.parse::<usize>().map_err(|_| unknown())?;
    let reps = reps.parse::<usize>().map_err(|_| unknown())?;
    Ok((count, reps))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decompress_v1() -> Result<()> {
        assert_eq!(decompressed_len_v1("ADVENT")?, "ADVENT".len());
        assert_eq!(decompressed_len_v1("A(1x5)BC")?, "ABBBBBC".len());
        assert_eq!(decompressed_len_v1("(3x3)XYZ")?, "XYZXYZXYZ".len());
        assert_eq!(
            decompressed_len_v1("A(2x2)BCD(2x2)EFG")?,
            "ABCBCDEFEFG".len()
        );
        assert_eq!(decompressed_len_v1("(6x1)(1x3)A")?, "(1x3)A".len());
        assert_eq!(
            decompressed_len_v1("X(8x2)(3x3)ABCY")?,
            "X(3x3)ABC(3x3)ABCY".len()
        );
        Ok(())
    }

    #[test]
    fn decompress_v2() -> Result<()> {
        assert_eq!(decompressed_len_v2("(3x3)XYZ")?, "XYZXYZXYZ".len());
        assert_eq!(
            decompressed_len_v2("X(8x2)(3x3)ABCY")?,
            "XABCABCABCABCABCABCY".len()
        );
        assert_eq!(
            decompressed_len_v2("(27x12)(20x12)(13x14)(7x10)(1x12)A")?,
            241920
        );
        assert_eq!(
            decompressed_len_v2("(25x3)(3x3)ABC(2x3)XY(5x2)PQRSTX(18x9)(3x2)TWO(5x7)SEVEN")?,
            445
        );
        Ok(())
    }
}

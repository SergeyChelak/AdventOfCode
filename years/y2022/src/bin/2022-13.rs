use launcher::{ExitCode, Result};

use std::iter::Peekable;
use std::str::FromStr;

fn main() -> ExitCode {
    launcher::run("Day 13: Distress Signal", parse, part1, part2)
}

fn parse(data: &str) -> Result<Vec<Node>> {
    let packets = data
        .split("\n")
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(str::parse)
        .collect::<Result<Vec<Node>>>()?;
    if packets.len() % 2 != 0 {
        return Err("the last pair of packets is incomplete".into());
    }
    Ok(packets)
}

fn part1(packets: &[Node]) -> Result<usize> {
    let sum = packets
        .chunks(2)
        .enumerate()
        .filter(|(_, chunk)| chunk[0] <= chunk[1])
        .map(|(i, _)| i + 1)
        .sum::<usize>();
    Ok(sum)
}

fn part2(packets: &[Node]) -> Result<usize> {
    let mut array = packets.to_vec();

    let div1 = "[[2]]".parse::<Node>()?;
    let div2 = "[[6]]".parse::<Node>()?;

    array.push(div1.clone());
    array.push(div2.clone());

    array.sort();

    let product = array
        .iter()
        .enumerate()
        .filter(|(_, x)| **x == div1 || **x == div2)
        .map(|(i, _)| i + 1)
        .product::<usize>();
    Ok(product)
}

type Int = u32;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Node {
    Number(Int),
    List(Vec<Node>),
}

impl Ord for Node {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        use Node::*;
        match (self, other) {
            (Number(l), Number(r)) => l.cmp(r),
            (List(l), List(r)) => {
                for (left_item, right_item) in l.iter().zip(r.iter()) {
                    let res = left_item.cmp(right_item);
                    if res != std::cmp::Ordering::Equal {
                        return res;
                    }
                }
                l.len().cmp(&r.len())
            }
            (Number(l), List(_)) => List(vec![Number(*l)]).cmp(other),
            (List(_), Number(r)) => self.cmp(&List(vec![Number(*r)])),
        }
    }
}

impl PartialOrd for Node {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl FromStr for Node {
    type Err = launcher::Error;

    fn from_str(value: &str) -> Result<Self> {
        let mut iter = tokenize(value).into_iter().peekable();
        parse_node_iter(&mut iter)
    }
}

fn parse_node_iter<I>(iter: &mut Peekable<I>) -> Result<Node>
where
    I: Iterator<Item = Token>,
{
    match iter.next().ok_or("a packet without a value")? {
        Token::Number(val) => Ok(Node::Number(val)),
        Token::Open => {
            let mut array = Vec::new();
            while let Some(token) = iter.peek() {
                match token {
                    Token::Close => {
                        break;
                    }
                    _ => {
                        let node = parse_node_iter(iter)?;
                        array.push(node);
                    }
                }
            }
            iter.next();
            Ok(Node::List(array))
        }
        Token::Close => Err("a packet starts with `]`".into()),
    }
}

#[derive(Debug, Clone)]
enum Token {
    Open,
    Close,
    Number(Int),
}

fn tokenize(s: &str) -> Vec<Token> {
    let mut iter = s.trim().chars().peekable();
    let mut tokens = Vec::new();
    let mut accumulator: Option<Int> = None;
    while let Some(ch) = iter.next() {
        match ch {
            '[' => tokens.push(Token::Open),
            ']' => tokens.push(Token::Close),
            _ if ch.is_ascii_digit() => {
                let digit = ch.to_digit(10).unwrap();
                accumulator = accumulator.map(|x| x * 10 + digit).or(Some(digit));
                let has_more_digits = iter.peek().map(|x| x.is_ascii_digit()).unwrap_or(false);
                if !has_more_digits {
                    tokens.push(Token::Number(accumulator.unwrap()));
                    accumulator = None;
                }
            }
            _ => {
                // no op
            }
        }
    }
    tokens
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_1() -> Result<()> {
        assert_eq!(part1(&example()?)?, 13);
        Ok(())
    }

    #[test]
    fn case_2() -> Result<()> {
        assert_eq!(part2(&example()?)?, 140);
        Ok(())
    }

    fn example() -> Result<Vec<Node>> {
        let input = "[1,1,3,1,1]
        [1,1,5,1,1]

        [[1],[2,3,4]]
        [[1],4]

        [9]
        [[8,7,6]]

        [[4,4],4,4]
        [[4,4],4,4,4]

        [7,7,7,7]
        [7,7,7]

        []
        [3]

        [[[]]]
        [[]]

        [1,[2,[3,[4,[5,6,7]]]],8,9]
        [1,[2,[3,[4,[5,6,0]]]],8,9]
";
        parse(input)
    }
}

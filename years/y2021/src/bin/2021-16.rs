use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 16: Packet Decoder", parse, part1, part2)
}

fn parse(input: &str) -> Result<Vec<Int>> {
    chars_to_bitmap(&str_to_chars(input))
}

fn part1(bitmap: &[Int]) -> Result<Int> {
    let mut sum = 0;

    let mut stack = vec![Transmission::with_bitmap(bitmap.to_vec())];
    while let Some(mut tx) = stack.pop() {
        while let Some(version) = tx.consume_version_checked() {
            sum += version;
            let id = tx.consume_type_id()?;
            match id {
                4 => {
                    tx.consume_literal()?;
                }
                _ => {
                    if tx.consume_bool()? {
                        _ = tx.consume_sub_packets_count()?;
                    } else {
                        let len = tx.consume_length()?;
                        let packet = tx.consume_packet(len)?;
                        let inner_tx = Transmission::with_bitmap(packet);
                        stack.push(inner_tx);
                    }
                }
            }
        }
    }
    Ok(sum)
}

fn part2(bitmap: &[Int]) -> Result<Int> {
    let result = interpret(bitmap.to_vec())?;
    let [value] = result.as_slice() else {
        return Err(format!("one outermost packet is expected, found {}", result.len()).into());
    };
    Ok(*value)
}

#[derive(Debug)]
enum Operator {
    Sum,
    Product,
    Min,
    Max,
    Greater,
    Less,
    Equal,
}

impl From<Int> for Operator {
    fn from(value: Int) -> Self {
        match value {
            0 => Self::Sum,
            1 => Self::Product,
            2 => Self::Min,
            3 => Self::Max,
            5 => Self::Greater,
            6 => Self::Less,
            7 => Self::Equal,
            _ => unreachable!(),
        }
    }
}

enum Token {
    Literal(Int),
    Operation(Operator, usize),
}

fn interpret(bitmap: Vec<Int>) -> Result<Vec<Int>> {
    let mut tx = Transmission::with_bitmap(bitmap);
    let mut tokens = Vec::<Token>::new();
    while tx.consume_version_checked().is_some() {
        let id = tx.consume_type_id()?;
        if id == 4 {
            let literal = tx.consume_literal()?;
            tokens.push(Token::Literal(literal));
            continue;
        }

        let operator = Operator::from(id);
        let is_amount = tx.consume_bool()?;
        if is_amount {
            let count = tx.consume_sub_packets_count()?;
            tokens.push(Token::Operation(operator, count));
            continue;
        }
        let len = tx.consume_length()?;
        let packet = tx.consume_packet(len)?;
        let inner = interpret(packet)?;
        tokens.push(Token::Operation(operator, inner.len()));
        inner
            .into_iter()
            .rev()
            .map(Token::Literal)
            .for_each(|t| tokens.push(t));
    }
    eval_prefix(tokens)
}

fn eval_prefix(mut tokens: Vec<Token>) -> Result<Vec<Int>> {
    let mut stack = Vec::<Int>::new();

    while let Some(token) = tokens.pop() {
        match token {
            Token::Literal(val) => stack.push(val),
            Token::Operation(operator, count) => {
                let first_param = stack
                    .len()
                    .checked_sub(count)
                    .ok_or("an operator has fewer sub-packets than it declares")?;
                let params = stack.split_off(first_param);
                let value = eval_operator(&operator, &params)?;
                stack.push(value)
            }
        }
    }
    Ok(stack)
}

fn eval_operator(operator: &Operator, params: &[Int]) -> Result<Int> {
    let value = match operator {
        Operator::Sum => params.iter().sum::<Int>(),
        Operator::Product => params.iter().product::<Int>(),
        Operator::Min => *params.iter().min().ok_or("(min) params are empty")?,
        Operator::Max => *params.iter().max().ok_or("(max) params are empty")?,
        Operator::Greater => {
            check_comparison(params)?;
            (params[1] > params[0]) as Int
        }
        Operator::Less => {
            check_comparison(params)?;
            (params[1] < params[0]) as Int
        }
        Operator::Equal => {
            check_comparison(params)?;
            (params[1] == params[0]) as Int
        }
    };
    Ok(value)
}

fn check_comparison(params: &[Int]) -> Result<()> {
    if params.len() != 2 {
        return Err(format!("a comparison of {} params instead of 2", params.len()).into());
    }
    Ok(())
}

type Int = usize;

const CUT_SHORT: &str = "the transmission ends in the middle of a packet";

struct Transmission {
    bitmap: Vec<Int>,
    ptr: usize,
}

impl Transmission {
    fn with_bitmap(bitmap: Vec<Int>) -> Self {
        Self { bitmap, ptr: 0 }
    }

    fn has_more(&self) -> bool {
        self.ptr < self.bitmap.len()
    }

    fn consume(&mut self, count: usize) -> Result<&[Int]> {
        let slice = self
            .bitmap
            .get(self.ptr..self.ptr + count)
            .ok_or(CUT_SHORT)?;
        self.ptr += count;
        Ok(slice)
    }

    fn consume_digit(&mut self, count: usize) -> Result<Int> {
        Ok(self.consume(count)?.iter().fold(0, |acc, x| (acc << 1) | x))
    }

    fn consume_bool(&mut self) -> Result<bool> {
        let value = *self.bitmap.get(self.ptr).ok_or(CUT_SHORT)?;
        self.ptr += 1;
        Ok(value == 1)
    }

    fn consume_version_checked(&mut self) -> Option<Int> {
        if !self.has_more() {
            return None;
        }
        if self.bitmap.len() - self.ptr < 6 {
            return None;
        }
        self.consume_version().ok()
    }

    fn consume_version(&mut self) -> Result<Int> {
        self.consume_digit(3)
    }

    fn consume_type_id(&mut self) -> Result<Int> {
        self.consume_digit(3)
    }

    fn consume_length(&mut self) -> Result<Int> {
        self.consume_digit(15)
    }

    fn consume_literal(&mut self) -> Result<Int> {
        let mut acc = 0;
        let mut has_more = true;
        while has_more {
            let digit = self.consume_digit(5)?;
            let bit_5 = 1 << 4;
            has_more = digit & bit_5 != 0;
            acc = (acc << 4) | (digit & !bit_5);
        }
        Ok(acc)
    }

    fn consume_packet(&mut self, count: usize) -> Result<Vec<Int>> {
        Ok(self.consume(count)?.to_vec())
    }

    fn consume_sub_packets_count(&mut self) -> Result<Int> {
        self.consume_digit(11)
    }
}

fn chars_to_bitmap(chars: &[char]) -> Result<Vec<Int>> {
    let bits = chars
        .iter()
        .map(|ch| transform(*ch))
        .collect::<Result<Vec<_>>>()?;
    Ok(bits.concat())
}

fn transform(ch: char) -> Result<[Int; 4]> {
    let bits = match ch {
        '0' => [0, 0, 0, 0],
        '1' => [0, 0, 0, 1],
        '2' => [0, 0, 1, 0],
        '3' => [0, 0, 1, 1],
        '4' => [0, 1, 0, 0],
        '5' => [0, 1, 0, 1],
        '6' => [0, 1, 1, 0],
        '7' => [0, 1, 1, 1],
        '8' => [1, 0, 0, 0],
        '9' => [1, 0, 0, 1],
        'A' => [1, 0, 1, 0],
        'B' => [1, 0, 1, 1],
        'C' => [1, 1, 0, 0],
        'D' => [1, 1, 0, 1],
        'E' => [1, 1, 1, 0],
        'F' => [1, 1, 1, 1],
        _ => return Err(format!("`{ch}` is not a hexadecimal digit").into()),
    };
    Ok(bits)
}

fn str_to_chars(s: &str) -> Vec<char> {
    s.trim().chars().collect::<Vec<_>>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transmission_consume_literal() -> Result<()> {
        let mut tx = Transmission::with_str("D2FE28")?;
        let version = tx.consume_version()?;
        assert_eq!(version, 0b110);

        let type_id = tx.consume_version()?;
        assert_eq!(type_id, 0b100);

        let literal = tx.consume_literal()?;
        assert_eq!(literal, 0b011111100101);
        Ok(())
    }

    #[test]
    fn transmission_consume_packets_count() -> Result<()> {
        let mut tx = Transmission::with_str("EE00D40C823060")?;
        assert_eq!(7, tx.consume_version()?);
        assert_eq!(3, tx.consume_type_id()?);
        assert!(tx.consume_bool()?);

        assert_eq!(3, tx.consume_sub_packets_count()?);

        _ = tx.consume_version()?;
        assert_eq!(4, tx.consume_type_id()?);
        assert_eq!(1, tx.consume_literal()?);

        _ = tx.consume_version()?;
        assert_eq!(4, tx.consume_type_id()?);
        assert_eq!(2, tx.consume_literal()?);

        _ = tx.consume_version()?;
        assert_eq!(4, tx.consume_type_id()?);
        assert_eq!(3, tx.consume_literal()?);
        Ok(())
    }

    #[test]
    fn transmission_consume_packets() -> Result<()> {
        let mut root_tx = Transmission::with_str("38006F45291200")?;
        let version = root_tx.consume_version()?;
        assert_eq!(version, 0b001);

        let type_id = root_tx.consume_type_id()?;
        assert_eq!(type_id, 0b110);

        let len_id = root_tx.consume_bool()?;
        assert!(!len_id);

        let length = root_tx.consume_length()?;
        assert_eq!(length, 27);

        let package = root_tx.consume_packet(length)?;
        let mut tx_1 = Transmission::with_bitmap(package);
        _ = tx_1.consume_version()?;
        assert_eq!(tx_1.consume_type_id()?, 4);
        assert_eq!(tx_1.consume_literal()?, 10);
        _ = tx_1.consume_version()?;
        assert_eq!(tx_1.consume_type_id()?, 4);
        assert_eq!(tx_1.consume_literal()?, 20);
        Ok(())
    }

    #[test]
    fn cases_2() -> Result<()> {
        let cases = [
            ("C200B40A82", 3),
            ("04005AC33890", 54),
            ("880086C3E88112", 7),
            ("CE00C43D881120", 9),
            // cmp
            ("D8005AC2A8F0", 1),
            ("F600BC2D8F", 0),
            ("9C005AC2F8F0", 0),
            ("9C0141080250320F1802104A08", 1),
        ];
        for (inp, out) in cases {
            let bitmap = parse(inp)?;
            assert_eq!(out, part2(&bitmap)?);
        }
        Ok(())
    }

    impl Transmission {
        fn with_str(s: &str) -> Result<Self> {
            Ok(Self::with_bitmap(parse(s)?))
        }
    }
}

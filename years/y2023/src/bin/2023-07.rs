use launcher::{ExitCode, Result};

use std::collections::HashMap;

fn main() -> ExitCode {
    launcher::run("Day 7: Camel Cards", parse, part1, part2)
}

type Int = i64;

struct Item {
    hand: String,
    bid: Int,
}

fn remap_hand(s: &str, priority: &str) -> Result<String> {
    let map: HashMap<char, char> = priority
        .chars()
        .rev()
        .enumerate()
        .map(|(idx, ch)| (ch, (b'a' + idx as u8) as char))
        .collect();
    s.chars()
        .map(|ch| {
            map.get(&ch)
                .ok_or_else(|| format!("unexpected card `{ch}` in the hand `{s}`").into())
        })
        .collect()
}

#[repr(u8)]
#[derive(PartialOrd, Ord, PartialEq, Eq, Debug)]
enum HandType {
    HighCard,
    OnePair,
    TwoPair,
    ThreeOfKind,
    FullHouse,
    FourOfKind,
    FiveOfKind,
}

fn hand_kind(s: &str) -> HandType {
    let mut entries = [0u8; 13];
    s.chars().for_each(|ch| {
        let index = (ch as u8 - b'a') as usize;
        entries[index] += 1;
    });
    let mut arr = [0u8; 6];
    for val in entries {
        arr[val as usize] += 1;
    }
    if arr[5] == 1 {
        return HandType::FiveOfKind;
    }
    if arr[4] == 1 {
        return HandType::FourOfKind;
    }
    if arr[3] == 1 && arr[2] == 1 {
        return HandType::FullHouse;
    }
    if arr[3] == 1 {
        return HandType::ThreeOfKind;
    }
    if arr[2] == 2 {
        return HandType::TwoPair;
    }
    if arr[2] == 1 {
        return HandType::OnePair;
    }
    HandType::HighCard
}

fn hand_kind_wildcard(s: &str) -> HandType {
    let mut entries = [0u8; 13];
    s.chars().for_each(|ch| {
        let index = (ch as u8 - b'a') as usize;
        entries[index] += 1;
    });

    let mut arr = [0u8; 6];
    for val in entries {
        arr[val as usize] += 1;
    }
    if arr[5] == 1 {
        return HandType::FiveOfKind;
    }

    let jokers = entries[0];
    if arr[4] == 1 {
        return if jokers == 0 {
            HandType::FourOfKind
        } else {
            HandType::FiveOfKind
        };
    }

    if arr[3] == 1 {
        return match jokers {
            3 => {
                if arr[2] == 1 {
                    HandType::FiveOfKind
                } else {
                    HandType::FourOfKind
                }
            }
            2 => HandType::FiveOfKind,
            1 => HandType::FourOfKind,
            _ => {
                assert_eq!(jokers, 0, "Incorrect state (1)");
                if arr[2] == 1 {
                    HandType::FullHouse
                } else {
                    assert_eq!(arr[2], 0, "Incorrect state (5)");
                    HandType::ThreeOfKind
                }
            }
        };
    }
    if arr[2] == 2 {
        return match jokers {
            2 => HandType::FourOfKind,
            1 => HandType::FullHouse,
            _ => {
                assert_eq!(jokers, 0, "Incorrect state (2)");
                HandType::TwoPair
            }
        };
    }

    if arr[2] == 1 {
        return match jokers {
            2 | 1 => HandType::ThreeOfKind, // ????
            _ => {
                assert_eq!(jokers, 0, "Incorrect state (3) {}", s);
                HandType::OnePair
            }
        };
    }

    assert!(jokers < 2, "Incorrect state (4)");
    if jokers == 1 {
        HandType::OnePair
    } else {
        HandType::HighCard
    }
}

fn parse(input: &str) -> Result<Vec<Item>> {
    let items = input
        .lines()
        .filter_map(|s| {
            let (h, b) = s.split_once(' ')?;
            let bid = b.parse::<Int>().ok()?;
            Some(Item {
                hand: h.to_string(),
                bid,
            })
        })
        .collect::<Vec<_>>();
    // the kind of a hand is found by counting the labels of its five cards
    if let Some(item) = items.iter().find(|item| item.hand.chars().count() != 5) {
        return Err(format!("`{}` is not a hand of five cards", item.hand).into());
    }
    Ok(items)
}

fn remap_hands(items: &[Item], priority: &str) -> Result<Vec<Item>> {
    items
        .iter()
        .map(|item| {
            Ok(Item {
                hand: remap_hand(&item.hand, priority)?,
                ..*item
            })
        })
        .collect()
}

fn total_winnings(
    items: &[Item],
    priority: &str,
    kind_cmp: &dyn Fn(&str) -> HandType,
) -> Result<Int> {
    let mut input = remap_hands(items, priority)?;
    input.sort_by(|a, b| {
        let kind_a = kind_cmp(&a.hand);
        let kind_b = kind_cmp(&b.hand);
        kind_a.cmp(&kind_b).then(a.hand.cmp(&b.hand))
    });
    let winnings = input
        .iter()
        .enumerate()
        .map(|(rank, item)| (rank + 1) as Int * item.bid)
        .sum::<Int>();
    Ok(winnings)
}

fn part1(items: &[Item]) -> Result<Int> {
    total_winnings(items, "AKQJT98765432", &hand_kind)
}

fn part2(items: &[Item]) -> Result<Int> {
    total_winnings(items, "AKQT98765432J", &hand_kind_wildcard)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex() -> Result<()> {
        let lines = [
            "32T3K 765",
            "T55J5 684",
            "KK677 28",
            "KTJJT 220",
            "QQQJA 483",
        ];
        let items = parse(&lines.join("\n"))?;
        assert_eq!(part1(&items)?, 6440);
        assert_eq!(part2(&items)?, 5905);
        Ok(())
    }

    #[test]
    fn kind_pt1() {
        let p = "AKQJT98765432";
        [
            ("23456", HandType::HighCard),
            ("32T3K", HandType::OnePair),
            ("T55J5", HandType::ThreeOfKind),
            ("KK677", HandType::TwoPair),
            ("KTJJT", HandType::TwoPair),
            ("QQQJA", HandType::ThreeOfKind),
            ("AAAAA", HandType::FiveOfKind),
            ("AA8AA", HandType::FourOfKind),
            ("23332", HandType::FullHouse),
        ]
        .iter()
        .for_each(|(pattern, kind)| {
            let remapped = remap_hand(pattern, p).unwrap();
            assert_eq!(*kind, hand_kind(&remapped));
        });
    }

    #[test]
    fn kind_pt2() {
        let p = "AKQT98765432J";
        [
            ("QJJQ2", HandType::FourOfKind),
            ("32T3K", HandType::OnePair),
            ("KK677", HandType::TwoPair),
            ("T55J5", HandType::FourOfKind),
            ("KTJJT", HandType::FourOfKind),
            ("QQQJA", HandType::FourOfKind),
        ]
        .iter()
        .for_each(|(pattern, kind)| {
            let remapped = remap_hand(pattern, p).unwrap();
            assert_eq!(*kind, hand_kind_wildcard(&remapped));
        });
    }
}

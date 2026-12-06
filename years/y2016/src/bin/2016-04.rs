use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 4: Security Through Obscurity", parse, part1, part2)
}

struct RoomCode {
    encrypted_name: String,
    sector_id: i32,
    stored_checksum: String,
}

impl RoomCode {
    fn from_str(s: &str) -> Result<Self> {
        let unknown = || format!("unknown room `{s}`");
        let components = s.split('-').collect::<Vec<&str>>();
        let last_idx = components.len() - 1;
        let name = components[..last_idx]
            .iter()
            .map(|s| s.to_string())
            .collect::<Vec<String>>()
            .join("-");
        // the checksum counts letters by their distance from `a`
        if name
            .chars()
            .any(|ch| ch.is_alphabetic() && !ch.is_ascii_lowercase())
        {
            return Err(unknown().into());
        }
        let checksum_compound = components[last_idx];
        let split_index = checksum_compound.find('[').ok_or_else(unknown)?;
        let (sector_id, checksum) = checksum_compound.split_at(split_index);
        Ok(Self {
            encrypted_name: name,
            sector_id: sector_id.parse::<i32>().map_err(|_| unknown())?,
            stored_checksum: checksum
                .get(1..checksum.len() - 1)
                .ok_or_else(unknown)?
                .to_string(),
        })
    }

    #[allow(clippy::needless_range_loop)]
    fn calc_checksum(&self) -> String {
        let mut freq = [0i32; 26];
        let offset = b'a' as usize;
        for ch in self.encrypted_name.chars() {
            if !ch.is_alphabetic() {
                continue;
            }
            let index = ch as u8 as usize - offset;
            freq[index] += 1;
        }
        let mut char_data: Vec<(usize, i32)> = Vec::new();
        for i in 0..freq.len() {
            let val = freq[i];
            if val == 0 {
                continue;
            }
            char_data.push((i, val));
        }
        char_data.sort_by(|(a_code, a_freq), (b_code, b_freq)| {
            b_freq.cmp(a_freq).then(a_code.cmp(b_code))
        });
        char_data
            .iter()
            .take(5)
            .map(|(chr, _)| (chr + offset) as u8 as char)
            .collect::<String>()
    }

    fn is_valid_checksum(&self) -> bool {
        self.stored_checksum == self.calc_checksum()
    }

    fn decrypt_name(&self) -> String {
        let offset = b'a' as i32;
        self.encrypted_name
            .chars()
            .map(|ch| match ch {
                'a'..='z' => {
                    let code = (ch as u8 as i32 - offset + self.sector_id) % 26;
                    (code + offset) as u8 as char
                }
                ' ' | '-' => ' ',
                _ => ch,
            })
            .collect()
    }
}

fn parse(input: &str) -> Result<Vec<RoomCode>> {
    input.lines().map(RoomCode::from_str).collect()
}

fn part1(rooms: &[RoomCode]) -> Result<i32> {
    let sum = rooms
        .iter()
        .filter(|&code| code.is_valid_checksum())
        .map(|code| code.sector_id)
        .sum::<i32>();
    Ok(sum)
}

fn part2(rooms: &[RoomCode]) -> Result<i32> {
    rooms
        .iter()
        .filter(|&code| code.is_valid_checksum())
        .filter(|&code| code.decrypt_name() == "northpole object storage")
        .map(|code| code.sector_id)
        .next()
        .ok_or("no room named `northpole object storage`".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn room_decode() -> Result<()> {
        let room = RoomCode::from_str("aaaaa-bbb-z-y-x-123[abxyz]")?;
        assert_eq!(room.encrypted_name, "aaaaa-bbb-z-y-x");
        assert_eq!(room.sector_id, 123);
        assert_eq!(room.stored_checksum, "abxyz");
        Ok(())
    }

    #[test]
    fn calc_checksum() -> Result<()> {
        let room = RoomCode::from_str("aaaaa-bbb-z-y-x-123[abxyz]")?;
        assert_eq!(room.calc_checksum(), "abxyz");

        let room = RoomCode::from_str("a-b-c-d-e-f-g-h-987[abcde]")?;
        assert_eq!(room.calc_checksum(), "abcde");

        let room = RoomCode::from_str("not-a-real-room-404[oarel]")?;
        assert_eq!(room.calc_checksum(), "oarel");
        Ok(())
    }

    #[test]
    fn decrypt() -> Result<()> {
        let room = RoomCode::from_str("qzmt-zixmtkozy-ivhz-343[abxyz]")?;
        assert_eq!(room.decrypt_name(), "very encrypted name");
        Ok(())
    }
}

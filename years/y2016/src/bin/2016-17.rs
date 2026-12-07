use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 17: Two Steps Forward", parse, part1, part2)
}

fn parse(input: &str) -> Result<String> {
    Ok(input.trim_end().to_string())
}

fn part1(prefix: &str) -> Result<String> {
    find_path(prefix, true).ok_or("no path to the exit".into())
}

fn part2(prefix: &str) -> Result<usize> {
    let path = find_path(prefix, false).ok_or("no path to the exit")?;
    Ok(path.len())
}

struct Room {
    x: i32,
    y: i32,
    path: String,
}

impl Room {
    fn new() -> Self {
        Room {
            x: 0,
            y: 0,
            path: "".to_string(),
        }
    }

    fn adjacent_rooms(&self, prefix: &str) -> Vec<Self> {
        let chars = {
            let hash_input = format!("{prefix}{}", self.path);
            let mut hash = format!("{:x}", md5::compute(hash_input));
            hash.truncate(4);
            hash.chars().collect::<Vec<char>>()
        };
        let mut adjacent = Vec::with_capacity(4);
        // up, down, left, and right
        for (i, ch) in chars.iter().enumerate().take(4) {
            if !('b'..='f').contains(ch) {
                continue;
            }
            let room = match i {
                0 => {
                    // up
                    if self.y > 0 {
                        Some(Self {
                            x: self.x,
                            y: self.y - 1,
                            path: format!("{}U", self.path),
                        })
                    } else {
                        None
                    }
                }
                1 => {
                    // down
                    if self.y < 3 {
                        Some(Self {
                            x: self.x,
                            y: self.y + 1,
                            path: format!("{}D", self.path),
                        })
                    } else {
                        None
                    }
                }
                2 => {
                    // left
                    if self.x > 0 {
                        Some(Self {
                            x: self.x - 1,
                            y: self.y,
                            path: format!("{}L", self.path),
                        })
                    } else {
                        None
                    }
                }
                3 => {
                    // right
                    if self.x < 3 {
                        Some(Self {
                            x: self.x + 1,
                            y: self.y,
                            path: format!("{}R", self.path),
                        })
                    } else {
                        None
                    }
                }
                _ => None,
            };
            if let Some(room) = room {
                adjacent.push(room);
            }
        }
        adjacent
    }

    fn is_exit(&self) -> bool {
        self.x == 3 && self.y == 3
    }
}

fn find_path(prefix: &str, is_min_mode: bool) -> Option<String> {
    let mut path = None;
    let mut locations = vec![Room::new()];
    'outer: while !locations.is_empty() {
        let mut next_locations = Vec::with_capacity(2 * locations.len());
        for loc in &locations {
            let adjacent = loc.adjacent_rooms(prefix);
            for room in adjacent {
                if room.is_exit() {
                    path = Some(room.path.clone());
                    if is_min_mode {
                        break 'outer;
                    }
                } else {
                    next_locations.push(room);
                }
            }
        }
        locations = next_locations;
    }
    path
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(find_path("ihgpwlah", true).unwrap(), "DDRRRD");
        assert_eq!(find_path("kglvqrro", true).unwrap(), "DDUDRLRRUDRD");
        assert_eq!(
            find_path("ulqzkmiv", true).unwrap(),
            "DRURDRUDDLLDLUURRDULRLDUUDDDRR"
        );
    }
}

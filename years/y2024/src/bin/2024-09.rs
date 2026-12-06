use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 9: Disk Fragmenter", launcher::text, part1, part2)
}

fn part1(disk_map: &str) -> Result<usize> {
    let mut blocks = extract(disk_map)?;
    compact(&mut blocks);
    Ok(checksum(&blocks))
}

fn part2(disk_map: &str) -> Result<usize> {
    let (_, info) = extract_with_info(disk_map)?;
    Ok(files_checksum(&compact_whole_files(&info)))
}

type FileID = u32;

#[derive(Debug, Copy, Clone, PartialEq)]
enum Block {
    Free,
    File(FileID),
}

#[derive(Debug, Copy, Clone, PartialEq)]
struct BlockInfo {
    block: Block,
    start: usize,
    len: usize,
}

impl BlockInfo {
    fn is_free(&self) -> bool {
        self.block == Block::Free
    }
}

fn extract(s: &str) -> Result<Vec<Block>> {
    Ok(extract_with_info(s)?.0)
}

fn extract_with_info(s: &str) -> Result<(Vec<Block>, Vec<BlockInfo>)> {
    let mut blocks: Vec<Block> = Vec::new();
    let mut blocks_info: Vec<BlockInfo> = Vec::new();
    let mut id: FileID = 0;
    let mut is_file = true;
    for ch in s.trim().chars() {
        let val = ch
            .to_digit(10)
            .ok_or_else(|| format!("only digits are acceptable, not `{ch}`"))?;
        let block = if is_file {
            Block::File(id)
        } else {
            Block::Free
        };
        {
            let info = BlockInfo {
                block,
                start: blocks.len(),
                len: val as usize,
            };
            blocks_info.push(info);
        }
        for _ in 0..val {
            blocks.push(block);
        }
        if is_file {
            id += 1;
        }
        is_file = !is_file;
    }
    if blocks.is_empty() {
        return Err("the disk has no blocks".into());
    }
    Ok((blocks, blocks_info))
}

/// Moves each file once, in order of decreasing ID, to the leftmost free span that fits.
fn compact_whole_files(info: &[BlockInfo]) -> Vec<BlockInfo> {
    let (mut free, mut files): (Vec<BlockInfo>, Vec<BlockInfo>) =
        info.iter().partition(|block| block.is_free());
    for file in files.iter_mut().rev() {
        let span = free
            .iter_mut()
            .take_while(|span| span.start < file.start)
            .find(|span| span.len >= file.len);
        if let Some(span) = span {
            file.start = span.start;
            span.start += file.len;
            span.len -= file.len;
        }
    }
    files
}

fn files_checksum(files: &[BlockInfo]) -> usize {
    files
        .iter()
        .map(|file| match file.block {
            Block::Free => 0,
            Block::File(id) => (file.start..file.start + file.len).sum::<usize>() * id as usize,
        })
        .sum()
}

fn compact(arr: &mut [Block]) {
    let mut left = 0;
    let mut right = arr.len() - 1;
    while left < right {
        if arr[left] == Block::Free && arr[right] != Block::Free {
            arr.swap(left, right);
            left += 1;
            right -= 1;
            continue;
        }
        if arr[left] != Block::Free {
            left += 1;
        }
        if arr[right] == Block::Free {
            right -= 1;
        }
    }
}

fn checksum(arr: &[Block]) -> usize {
    arr.iter()
        .enumerate()
        .map(|(index, val)| match val {
            Block::Free => 0,
            Block::File(id) => index * *id as usize,
        })
        .sum::<usize>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_1() -> Result<()> {
        assert_eq!(1928, part1(EXAMPLE)?);
        Ok(())
    }

    #[test]
    fn case_2() -> Result<()> {
        assert_eq!(2858, part2(EXAMPLE)?);
        Ok(())
    }

    const EXAMPLE: &str = "2333133121414131402";

    #[test]
    fn extract_example() -> Result<()> {
        let output = extract("12345")?;
        let arr = [
            Block::File(0),
            Block::Free,
            Block::Free,
            Block::File(1),
            Block::File(1),
            Block::File(1),
            Block::Free,
            Block::Free,
            Block::Free,
            Block::Free,
            Block::File(2),
            Block::File(2),
            Block::File(2),
            Block::File(2),
            Block::File(2),
        ];
        assert_eq!(output.len(), arr.len());
        output
            .iter()
            .zip(arr.iter())
            .for_each(|(a, b)| assert_eq!(a, b));
        Ok(())
    }
}

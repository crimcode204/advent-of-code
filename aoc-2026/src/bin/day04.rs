use std::iter::zip;

use aoc_2026::solve;

fn part_1(raw_input: &str) -> usize {
    raw_input
        .split_whitespace()
        .map(|line| min_instruct(line.as_bytes()))
        .sum()
}

fn part_2(raw_input: &str) -> usize {
    let input: Vec<u8> = raw_input
        .bytes()
        .filter(|c| !c.is_ascii_whitespace())
        .collect();
    min_instruct(&input)
}

solve!(part_1, part_2);

fn min_instruct(barcode: &[u8]) -> usize {
    (1..barcode.len())
        .find(|&size| is_valid_size(barcode, size))
        .unwrap_or(barcode.len())
}

fn is_valid_size(barcode: &[u8], size: usize) -> bool {
    let mut seq = vec![b'?'; size];
    for chunk in barcode.chunks(size) {
        for (&c, s) in zip(chunk, &mut seq) {
            if c != b'?' {
                if *s == b'?' {
                    *s = c;
                } else if *s != c {
                    return false;
                }
            }
        }
    }
    true
}

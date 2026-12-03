use std::collections::HashMap;

use aoc_2026::solve;

fn part_1(raw_input: &str) -> u64 {
    let mut freq_list = collect_frequency_list(raw_input);
    let (highest, _, _) = freq_list.select_nth_unstable_by(3, |(_, a), (_, b)| b.cmp(a));

    highest.into_iter().map(|&mut (key, _)| key).product()
}

fn part_2(raw_input: &str) -> u64 {
    let mut freq_list = collect_frequency_list(raw_input);
    let (lowest, _, _) = freq_list.select_nth_unstable_by(3, |(_, a), (_, b)| a.cmp(b));

    lowest.into_iter().map(|&mut (key, _)| key).product()
}

solve!(part_1, part_2);

fn collect_frequency_list(raw_input: &str) -> Vec<(u64, usize)> {
    raw_input
        .split_whitespace()
        .filter_map(|line| line.parse().ok())
        .fold(HashMap::new(), |mut map, num| {
            *map.entry(num).or_insert(0) += 1;
            map
        })
        .into_iter()
        .collect()
}

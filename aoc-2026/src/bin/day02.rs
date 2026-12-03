#![feature(iter_map_windows)]

use std::iter;

use aoc_2026::solve;

fn part_1(raw_input: &str) -> u64 {
    iter::once('r')
        .chain(raw_input.trim().chars())
        .map(waypoint_to_num)
        .map_windows(|[x, y]| waypoint_distance(*x, *y))
        .sum()
}

fn part_2(raw_input: &str) -> u64 {
    iter::once('r')
        .chain(raw_input.trim().chars())
        .map(waypoint_to_num)
        .fold([0u64; 6], |mut counts, wp| {
            counts[wp as usize] += 1;
            counts
        })
        .into_iter()
        .enumerate()
        .rev()
        .filter(|&(_, count)| count > 0)
        .map(|(wp, count)| (wp as u64, (count - 1) * 6))
        .reduce(|(prev_wp, total_dist), (wp, dist)| {
            (wp, total_dist + waypoint_distance(prev_wp, wp) + dist)
        })
        .unwrap()
        .1
}

solve!(part_1, part_2);

fn waypoint_to_num(wp: char) -> u64 {
    match wp {
        'r' => 5,
        'o' => 0,
        'y' => 1,
        'g' => 2,
        'b' => 3,
        'v' => 4,
        char => panic!("bad input `{}`", char),
    }
}

fn waypoint_distance(x: u64, y: u64) -> u64 {
    if y > x { y - x } else { 6 - x + y }
}

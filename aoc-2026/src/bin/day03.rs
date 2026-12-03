use aoc_2026::solve;

fn part_1(raw_input: &str) -> usize {
    let grid: Vec<&[u8]> = raw_input.split_whitespace().map(str::as_bytes).collect();

    let mut count = 0usize;

    for i in 0..grid.len() {
        for j in 0..grid.len() {
            if grid[i][j] == b'#' {
                for size in 1..grid.len() - i.max(j) {
                    if grid[i + size][j + size] == b'#'
                        && grid[i][j + size] == b'#'
                        && grid[i + size][j] == b'#'
                    {
                        count += 1;
                    }
                }
            }
        }
    }

    count
}

fn part_2(raw_input: &str) -> usize {
    let grid: Vec<&[u8]> = raw_input.split_whitespace().map(str::as_bytes).collect();

    let mut count = 0usize;

    for i in 0..grid.len() {
        for j in 0..grid.len() {
            if grid[i][j] == b'#' {
                for size in 1..grid.len() - i {
                    for angle in (j + size).saturating_sub(grid.len() - 1)..size.min(j + 1) {
                        if grid[i + size][j + size - 2 * angle] == b'#'
                            && grid[i + angle][j + size - angle] == b'#'
                            && grid[i + size - angle][j - angle] == b'#'
                        {
                            count += 1
                        }
                    }
                }
            }
        }
    }

    count
}

solve!(part_1, part_2);

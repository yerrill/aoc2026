use std::collections::{HashSet, VecDeque};
use std::fs::read_to_string;

const DIRECTIONS: [(isize, isize); 4] = [(-1, 0), (0, 1), (1, 0), (0, -1)];

const BASE_COST: [(char, usize); 6] =
    [('|', 2), ('-', 3), ('F', 5), ('7', 7), ('L', 11), ('J', 13)];

/// Returns whether `ch` has an edge in `direction`.
///
/// Direction indices are ordered as up, right, down, left. The inverse
/// direction is always `direction ^ 2`, which keeps reciprocal connectivity
/// checks simple without a separate lookup table.
fn connects(ch: char, direction: usize) -> bool {
    matches!(
        (ch, direction),
        ('|', 0)
            | ('|', 2)
            | ('-', 1)
            | ('-', 3)
            | ('F', 1)
            | ('F', 2)
            | ('7', 2)
            | ('7', 3)
            | ('L', 0)
            | ('L', 1)
            | ('J', 0)
            | ('J', 3)
    )
}

/// Returns whether `ch` is one of the six known trace tile types.
fn is_trace(ch: char) -> bool {
    BASE_COST.iter().any(|&(trace, _)| trace == ch)
}

/// Returns the base print cost for a trace, or [`None`] for other tiles.
fn base_cost(ch: char) -> Option<usize> {
    BASE_COST
        .iter()
        .find(|&&(trace, _)| trace == ch)
        .map(|&(_, cost)| cost)
}

/// Converts two sorted direction indices into the corresponding trace shape.
///
/// Candidate generation always passes `(first, second)` with `first < second`,
/// so `shape` does not need to normalize its inputs.
fn shape(first: usize, second: usize) -> Option<char> {
    match (first, second) {
        (0, 2) => Some('|'),
        (1, 3) => Some('-'),
        (1, 2) => Some('F'),
        (2, 3) => Some('7'),
        (0, 1) => Some('L'),
        (0, 3) => Some('J'),
        _ => None,
    }
}

/// Returns whether a signed grid coordinate lies inside the rectangular board.
fn in_bounds(grid: &[Vec<char>], row: isize, col: isize) -> bool {
    row >= 0 && col >= 0 && row < grid.len() as isize && col < grid[0].len() as isize
}

/// Returns all in-bounds neighbors, including obstructions and known traces.
fn neighbors(grid: &[Vec<char>], row: usize, col: usize) -> Vec<(usize, usize)> {
    DIRECTIONS
        .iter()
        .filter_map(|&(row_delta, col_delta)| {
            let next_row = row as isize + row_delta;
            let next_col = col as isize + col_delta;
            in_bounds(grid, next_row, next_col).then_some((next_row as usize, next_col as usize))
        })
        .collect()
}

/// Classifies an unknown tile's four possible edges.
///
/// `required` edges face known traces that point back at this tile, so the
/// solution shape must include them. `possible` edges are still available:
/// each either faces a compatible known trace or another unknown. Boundary,
/// obstruction, and mismatched edges are neither. This split drives both
/// propagation and candidate enumeration.
fn connection_state(grid: &[Vec<char>], row: usize, col: usize) -> (Vec<usize>, Vec<usize>) {
    let mut required = Vec::new();
    let mut possible = Vec::new();

    for (direction, &(row_delta, col_delta)) in DIRECTIONS.iter().enumerate() {
        let next_row = row as isize + row_delta;
        let next_col = col as isize + col_delta;
        if !in_bounds(grid, next_row, next_col) {
            continue;
        }
        let next = grid[next_row as usize][next_col as usize];
        match next {
            '#' => {}
            '.' => possible.push(direction),
            ch if connects(ch, direction ^ 2) => {
                required.push(direction);
                possible.push(direction);
            }
            _ => {}
        }
    }

    (required, possible)
}

/// Lists every shape an unknown tile could currently take.
///
/// A candidate must use two possible edges and include every required edge.
/// No candidates means this state is contradictory; one candidate means the
/// tile is forced.
fn tile_candidates(grid: &[Vec<char>], row: usize, col: usize) -> Vec<char> {
    let (required, possible) = connection_state(grid, row, col);
    let mut candidates = Vec::new();

    if required.len() > 2 {
        return candidates;
    }

    for first in 0..4 {
        for second in (first + 1)..4 {
            if !possible.contains(&first) || !possible.contains(&second) {
                continue;
            }
            if required
                .iter()
                .any(|direction| *direction != first && *direction != second)
            {
                continue;
            }
            if let Some(ch) = shape(first, second) {
                candidates.push(ch);
            }
        }
    }

    candidates
}

/// Propagates forced placements outward from `start`, recording every change.
///
/// After a tile is set, its neighbors are re-enqueued because a previously
/// ambiguous neighbor may now be forced. The queue includes `start` itself,
/// which matters when the caller directly assigned that tile. Callers must
/// call [`undo`] if this returns `false`.
fn propagate_from(
    grid: &mut [Vec<char>],
    start: (usize, usize),
    changed: &mut Vec<(usize, usize)>,
) -> bool {
    let mut queue: VecDeque<(usize, usize)> = VecDeque::new();
    queue.push_back(start);
    queue.extend(neighbors(grid, start.0, start.1));

    while let Some((row, col)) = queue.pop_front() {
        if grid[row][col] != '.' {
            continue;
        }

        let candidates = tile_candidates(grid, row, col);
        let Some(candidate) = candidates.first().copied() else {
            return false;
        };
        if candidates.len() > 1 {
            continue;
        }

        grid[row][col] = candidate;
        changed.push((row, col));
        queue.extend(neighbors(grid, row, col));
    }

    true
}

/// Restores every tile changed during propagation to the damaged `.` state.
///
/// Each tile appears at most once in `changed`, so restoration does not need
/// to preserve the insertion order.
fn undo(grid: &mut [Vec<char>], changed: &[(usize, usize)]) {
    for &(row, col) in changed {
        grid[row][col] = '.';
    }
}

/// Counts every tile that must ultimately belong to the circuit.
///
/// Obstructions are excluded. Damaged traces are included because Part 2
/// requires every one of them to be repaired.
fn expected_length(grid: &[Vec<char>]) -> usize {
    grid.iter().flatten().filter(|&&ch| ch != '#').count()
}

/// The result of following one trace path through the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PathStatus {
    /// The path reached an unfinished tile before closing.
    Unknown,
    /// The path hit an invalid connection, boundary, or an already-seen tile.
    Invalid,
    /// The path closed at its starting tile after covering this many tiles.
    Closed(usize),
}

/// Follows one direction along a pipe path until it closes or becomes invalid.
///
/// Since trace paths contain no junctions, following each pipe's current
/// outgoing edge is enough to trace the entire circuit.
fn walk_path(grid: &[Vec<char>], start: (usize, usize)) -> PathStatus {
    let Some(mut direction) = (0..4).find(|&direction| connects(grid[start.0][start.1], direction))
    else {
        return PathStatus::Invalid;
    };
    let mut current = start;
    let mut visited = HashSet::from([start]);
    let mut length = 1;

    loop {
        let (row_delta, col_delta) = DIRECTIONS[direction];
        let next_row = current.0 as isize + row_delta;
        let next_col = current.1 as isize + col_delta;
        if !in_bounds(grid, next_row, next_col) {
            return PathStatus::Invalid;
        }
        current = (next_row as usize, next_col as usize);

        if current == start {
            if !connects(grid[start.0][start.1], direction ^ 2) {
                return PathStatus::Invalid;
            }
            return PathStatus::Closed(length);
        }

        let ch = grid[current.0][current.1];
        if ch == '.' {
            return PathStatus::Unknown;
        }
        if !is_trace(ch) || !connects(ch, direction ^ 2) {
            return PathStatus::Invalid;
        }
        if !visited.insert(current) {
            return PathStatus::Invalid;
        }
        length += 1;

        let Some(exit) = (0..4).find(|&next| connects(ch, next) && next != direction ^ 2) else {
            return PathStatus::Invalid;
        };
        direction = exit;
    }
}

/// Returns whether a propagation result contains a loop that cannot be final.
///
/// Every changed tile contains a known trace, so a newly closed loop includes
/// at least one of them. A closed loop shorter than `expected` necessarily
/// excludes another trace tile, making the branch impossible. Invalid paths
/// are rejected as well.
fn creates_bad_loop(grid: &[Vec<char>], changed: &[(usize, usize)], expected: usize) -> bool {
    changed
        .iter()
        .any(|&(row, col)| match walk_path(grid, (row, col)) {
            PathStatus::Unknown => false,
            PathStatus::Invalid => true,
            PathStatus::Closed(length) => length < expected,
        })
}

/// Validates every known trace's reciprocal connections.
///
/// Each trace edge must land in bounds on another trace that points back.
/// This catches dangling edges before [`walk_path`] classifies a full board.
fn all_connections_valid(grid: &[Vec<char>]) -> bool {
    for (row, cells) in grid.iter().enumerate() {
        for (col, &ch) in cells.iter().enumerate() {
            if ch == '.' || !is_trace(ch) {
                continue;
            }
            for (direction, &(row_delta, col_delta)) in DIRECTIONS.iter().enumerate() {
                if !connects(ch, direction) {
                    continue;
                }
                let next_row = row as isize + row_delta;
                let next_col = col as isize + col_delta;
                if !in_bounds(grid, next_row, next_col) {
                    return false;
                }
                let next = grid[next_row as usize][next_col as usize];
                if next == '#' || !connects(next, direction ^ 2) {
                    return false;
                }
            }
        }
    }
    true
}

/// Returns whether the completed board is exactly one giant closed circuit.
fn is_complete_circuit(grid: &[Vec<char>]) -> bool {
    if grid.iter().flatten().any(|&ch| ch == '.') || !all_connections_valid(grid) {
        return false;
    }

    let Some(start) = (0..grid.len())
        .flat_map(|row| (0..grid[row].len()).map(move |col| (row, col)))
        .find(|&(row, col)| is_trace(grid[row][col]))
    else {
        return false;
    };

    matches!(walk_path(grid, start), PathStatus::Closed(length) if length == expected_length(grid))
}

/// Applies Part 1's initial wave of forced deductions.
///
/// Starts are collected first because propagation can fill several unknowns
/// from any one start. Rechecking whether a queued start is still `.` avoids
/// duplicate writes and an inflated fill count.
fn initial_forced_moves(grid: &mut [Vec<char>]) -> Option<usize> {
    let mut total = 0;
    let starts: Vec<(usize, usize)> = (0..grid.len())
        .flat_map(|row| (0..grid[row].len()).map(move |col| (row, col)))
        .filter(|&(row, col)| grid[row][col] == '.')
        .collect();

    for start in starts {
        if grid[start.0][start.1] != '.' {
            continue;
        }
        let mut changed = Vec::new();
        if !propagate_from(grid, start, &mut changed) {
            undo(grid, &changed);
            return None;
        }
        total += changed.len();
    }

    Some(total)
}

/// Repeatedly fixes damaged tiles with only one locally viable hypothesis.
///
/// For each damaged tile, this temporarily tries every candidate shape. A
/// candidate survives only if forced propagation succeeds and does not close
/// a too-small loop. If exactly one candidate survives, it is installed and
/// propagated; if none do, the current state is contradictory.
///
/// Each pass either changes the board or terminates early. The `rounds` cap
/// is therefore a pragmatic fixed-point limit; in practice, these deductions
/// reduce the remaining work enough for efficient backtracking.
fn deduce_unique_tiles(
    grid: &mut [Vec<char>],
    expected: usize,
    rounds: usize,
) -> Option<(usize, usize)> {
    let mut total_deduced = 0;
    let mut total_propagated = 0;

    for _ in 0..rounds {
        let mut progressed = false;
        let starts: Vec<(usize, usize)> = (0..grid.len())
            .flat_map(|row| (0..grid[row].len()).map(move |col| (row, col)))
            .filter(|&(row, col)| grid[row][col] == '.')
            .collect();

        for start in starts {
            if grid[start.0][start.1] != '.' {
                continue;
            }

            let mut survivors = Vec::new();
            for candidate in tile_candidates(grid, start.0, start.1) {
                let mut changed = vec![start];
                grid[start.0][start.1] = candidate;
                let propagated = propagate_from(grid, start, &mut changed);
                if propagated && !creates_bad_loop(grid, &changed, expected) {
                    survivors.push(candidate);
                }
                undo(grid, &changed);
            }

            if survivors.is_empty() {
                return None;
            }
            if survivors.len() == 1 {
                grid[start.0][start.1] = survivors[0];
                let mut changed = Vec::new();
                let propagated = propagate_from(grid, start, &mut changed);
                total_deduced += 1;
                total_propagated += changed.len();
                if !propagated {
                    undo(grid, &changed);
                    return None;
                }
                progressed = true;
            }
        }

        let mut propagated_by_wave = Vec::new();
        let waves: Vec<(usize, usize)> = (0..grid.len())
            .flat_map(|row| (0..grid[row].len()).map(move |col| (row, col)))
            .filter(|&(row, col)| grid[row][col] == '.')
            .collect();
        for start in waves {
            if grid[start.0][start.1] != '.' {
                continue;
            }
            let mut changed = Vec::new();
            if !propagate_from(grid, start, &mut changed) {
                undo(grid, &changed);
                return None;
            }
            if !changed.is_empty() {
                progressed = true;
            }
            propagated_by_wave.extend(changed);
        }
        total_propagated += propagated_by_wave.len();

        if !progressed {
            break;
        }
    }

    Some((total_deduced, total_propagated))
}

/// Recursively backtracks over the most constrained remaining damaged tile.
///
/// Choosing a tile with the fewest candidates keeps the search narrow. Every
/// assignment triggers propagation and loop pruning; failed branches are
/// fully reverted through [`undo`].
fn search(grid: &mut [Vec<char>], expected: usize) -> bool {
    let Some((row, col)) = (0..grid.len())
        .flat_map(|row| (0..grid[row].len()).map(move |col| (row, col)))
        .filter(|&(row, col)| grid[row][col] == '.')
        .min_by_key(|&(row, col)| tile_candidates(grid, row, col).len())
    else {
        return is_complete_circuit(grid);
    };

    let candidates = tile_candidates(grid, row, col);
    if candidates.is_empty() {
        return false;
    }

    for candidate in candidates {
        let mut changed = vec![(row, col)];
        grid[row][col] = candidate;
        if !propagate_from(grid, (row, col), &mut changed) {
            undo(grid, &changed);
            continue;
        }
        if !creates_bad_loop(grid, &changed, expected) && search(grid, expected) {
            return true;
        }
        undo(grid, &changed);
    }

    false
}

/// Parses the rectangular puzzle input into a mutable character grid.
fn parse(input: &str) -> Vec<Vec<char>> {
    input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.chars().collect())
        .collect()
}

/// Sums print costs for known traces, including tile position factors.
///
/// The story's position factor is `1 + row + 1000 * column`. Obstructions and
/// damaged traces contribute zero, matching Part 1's scoring rule.
fn print_cost(grid: &[Vec<char>]) -> usize {
    grid.iter()
        .enumerate()
        .flat_map(|(row, cells)| {
            cells.iter().enumerate().map(move |(col, &ch)| {
                base_cost(ch).map_or(0, |cost| cost * (1 + row + 1000 * col))
            })
        })
        .sum()
}

/// Solves one board and returns fill count, Part 1 cost, and optional Part 2 cost.
///
/// Part 1 is scored immediately after initial forced moves, before installing
/// the stronger hypotheses used by Part 2.
fn solve(input: &str) -> (usize, usize, Option<usize>) {
    let mut grid = parse(input);
    let Some(filled) = initial_forced_moves(&mut grid) else {
        return (0, 0, None);
    };
    let part1 = print_cost(&grid);
    let expected = expected_length(&grid);
    if deduce_unique_tiles(&mut grid, expected, 30).is_none() {
        return (filled, part1, None);
    }
    if search(&mut grid, expected) {
        return (filled, part1, Some(print_cost(&grid)));
    }
    (filled, part1, None)
}

fn main() {
    let input = read_to_string("input.txt").unwrap();
    let (filled, part1, part2) = solve(&input);
    println!("Filled {filled} damaged traces");
    println!("Part 1: {part1}");
    match part2 {
        Some(answer) => println!("Part 2: {answer}"),
        None => println!("Part 2: no solution found"),
    }
}

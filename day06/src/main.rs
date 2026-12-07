use std::collections::HashSet;
use std::fs::read_to_string;

fn connectivity_levels(
    matrix: &Vec<Vec<usize>>,
) -> (
    HashSet<usize>,
    HashSet<usize>,
    HashSet<usize>,
    HashSet<usize>,
) {
    let size = matrix.len();
    let outbound = |row: usize| matrix[row].iter().sum::<usize>();
    let inbound = |col: usize| matrix.iter().map(|row| row[col]).sum::<usize>();

    let out_plus_in = (0..size)
        .into_iter()
        .enumerate()
        .map(|(i, col)| (i, outbound(col) + inbound(col)))
        .filter(|(_, conn)| *conn >= 2)
        .collect::<Vec<_>>();

    let all = out_plus_in.iter().map(|(i, _)| *i);

    let corners = out_plus_in
        .iter()
        .filter(|(_, conn)| *conn == 2)
        .map(|(i, _)| *i);

    let outer_ring = out_plus_in
        .iter()
        .filter(|(_, conn)| *conn <= 3)
        .map(|(i, _)| *i);

    let inner_nodes = out_plus_in
        .iter()
        .filter(|(_, conn)| *conn >= 4)
        .map(|(i, _)| *i);

    (
        HashSet::from_iter(all),
        HashSet::from_iter(corners),
        HashSet::from_iter(outer_ring),
        HashSet::from_iter(inner_nodes),
    )
}

fn get_connected_nodes(matrix: &Vec<Vec<usize>>, i: usize, set: &mut HashSet<usize>) {
    let size = matrix.len();

    for out in 0..size {
        if matrix[i][out] >= 1 {
            set.insert(out);
        }
    }

    for inb in 0..size {
        if matrix[inb][i] >= 1 {
            set.insert(inb);
        }
    }
}

fn advance_set(
    matrix: &Vec<Vec<usize>>,
    current: &mut HashSet<usize>,
    remaining: &mut HashSet<usize>,
) {
    let mut change: HashSet<usize> = HashSet::new();

    for i in current.drain() {
        get_connected_nodes(matrix, i, &mut change);
    }

    let new_ring = remaining.intersection(&change);
    current.extend(new_ring);

    remaining.retain(|e| !current.contains(e));
}

fn part1(matrix: &Vec<Vec<usize>>) -> usize {
    let (_, _, mut current_ring, mut remaining_nodes) = connectivity_levels(matrix);

    while current_ring.len() > 1 {
        advance_set(matrix, &mut current_ring, &mut remaining_nodes);
    }

    current_ring.drain().next().unwrap()
}

fn first_row(
    matrix: &Vec<Vec<usize>>,
    corner_start: usize,
    other_corners: &HashSet<usize>,
    current: &HashSet<usize>,
) -> Vec<usize> {
    let mut order = Vec::new();

    let mut next: Option<usize> = Some(corner_start);
    let mut possible_next: HashSet<usize> = HashSet::new();

    while let Some(i) = next {
        order.push(i);
        possible_next.clear();
        get_connected_nodes(matrix, i, &mut possible_next);
        possible_next.retain(|e| current.contains(e) && !order.contains(e));
        next = possible_next.drain().next();

        if other_corners.contains(&i) {
            break;
        }
    }

    order
}

fn next_line(
    matrix: &Vec<Vec<usize>>,
    last_line: &Vec<usize>,
    remaining: &mut HashSet<usize>,
) -> Vec<usize> {
    let mut line: Vec<usize> = vec![0; last_line.len()];
    let mut next_nodes: HashSet<usize> = HashSet::new();

    for i in 0..last_line.len() {
        get_connected_nodes(matrix, last_line[i], &mut next_nodes);
        next_nodes.retain(|e| remaining.contains(e));
        assert!(next_nodes.len() == 1, "i: {i:?} next: {next_nodes:?}");
        let found = next_nodes.drain().next().unwrap();
        line[i] = found;
        remaining.remove(&found);
    }

    line
}

fn find(grid: &Vec<Vec<usize>>, target: usize) -> (i64, i64) {
    for (i, row) in grid.iter().enumerate() {
        for (j, &v) in row.iter().enumerate() {
            if v == target {
                return (i as i64, j as i64);
            }
        }
    }
    unreachable!();
}

fn check(grid: &Vec<Vec<usize>>) -> Option<(i64, i64)> {
    let targets = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];

    let (id_1, (target_i, target_j)) = targets[0];
    let (pos_i, pos_j) = find(grid, id_1);
    let offset = (target_i - pos_i, target_j - pos_j);

    targets
        .iter()
        .all(|&(id, (ti, tj))| {
            let (i, j) = find(grid, id);
            (i + offset.0, j + offset.1) == (ti, tj)
        })
        .then_some(offset)
}

fn rotate(grid: &mut Vec<Vec<usize>>) {
    assert_eq!(grid.len(), grid[0].len());
    let size = grid.len();

    for r in 0..size {
        for c in (r + 1)..size {
            let tmp = grid[r][c];
            grid[r][c] = grid[c][r];
            grid[c][r] = tmp;
        }
    }

    for row in grid.iter_mut() {
        row.reverse();
    }
}

fn flip(matrix: &mut Vec<Vec<usize>>) {
    matrix.reverse();
}

fn part2(matrix: &Vec<Vec<usize>>) -> (i64, i64) {
    let (mut remaining, mut corners, current_ring, _) = connectivity_levels(matrix);

    let first_corner = *corners.iter().next().unwrap();
    corners.remove(&first_corner);

    let mut lines: Vec<Vec<usize>> = Vec::new();
    lines.push(first_row(matrix, first_corner, &corners, &current_ring));

    remaining.retain(|e| !&lines[0].contains(e));

    while !remaining.is_empty() {
        lines.push(next_line(matrix, &lines[lines.len() - 1], &mut remaining));
    }

    for _ in 0..2 {
        for _ in 0..4 {
            if let Some((offset_i, offset_j)) = check(&lines) {
                let (i, j) = find(&lines, 2026);
                return (i + offset_i, j + offset_j);
            }
            rotate(&mut lines);
        }
        flip(&mut lines);
    }
    panic!("no orientation matched");
}
fn main() {
    let input = read_to_string("../input/day06.txt").unwrap();

    let lines = input
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| {
            let (a, b) = l.split_once('-').unwrap();
            let c = b
                .split(',')
                .map(|i| i.parse::<usize>().unwrap())
                .collect::<Vec<_>>();
            (a.parse::<usize>().unwrap(), c)
        })
        .collect::<Vec<_>>();

    let max = lines.iter().map(|(a, _)| a).max().unwrap();

    let matrix = {
        let mut adj = vec![vec![0; *max + 1]; *max + 1];

        lines.iter().for_each(|(a, b)| {
            b.iter().for_each(|c| {
                adj[*a][*c] += 1;
            });
        });
        adj
    };

    let p2 = part2(&matrix);

    println!("Part 1: {}", part1(&matrix));
    println!("Part 1: {},{}", p2.0, p2.1);
}

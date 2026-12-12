use std::collections::{HashSet, VecDeque};
use std::fs::read_to_string;

const POINT: [char; 6] = ['|', '-', 'F', '7', 'L', 'J'];

const DIRS: [((isize, isize), (isize, isize)); 6] = [
    ((-1, 0), (1, 0)),
    ((0, -1), (0, 1)),
    ((0, 1), (1, 0)),
    ((0, -1), (1, 0)),
    ((0, 1), (-1, 0)),
    ((0, -1), (-1, 0)),
];

const COST: [usize; 6] = [2, 3, 5, 7, 11, 13];

fn add(p: usize, d: isize) -> Option<usize> {
    let i: isize = p.try_into().ok()?;
    (i + d).try_into().ok()
}

fn add_point(p: (usize, usize), d: (isize, isize)) -> Option<(usize, usize)> {
    Some((add(p.0, d.0)?, add(p.1, d.1)?))
}

/// Does the shape `ch` connect in direction `dir`?
fn connects_from(ch: char, dir: (isize, isize)) -> bool {
    let i = POINT.iter().position(|c| *c == ch).unwrap();
    DIRS[i].0 == dir || DIRS[i].1 == dir
}

/// The char in the direction to connect also connects back
fn can_connect(dir: (isize, isize), ch: char) -> bool {
    if ch == '#' {
        return false;
    }
    if ch == '.' {
        return true;
    }
    connects_from(ch, (-dir.0, -dir.1))
}

fn get_char(grid: &Vec<Vec<char>>, p: (usize, usize)) -> Option<char> {
    Some(*grid.get(p.0).and_then(|r| r.get(p.1))?)
}

fn get_chars(grid: &Vec<Vec<char>>, p: (usize, usize), i: usize) -> Option<(char, char)> {
    let (d1, d2) = DIRS[i];
    let p1 = add_point(p, d1)?;
    let p2 = add_point(p, d2)?;
    Some((get_char(grid, p1)?, get_char(grid, p2)?))
}

/// Given surrounding tiles, a tile must be filled
fn try_tile_must(grid: &Vec<Vec<char>>, p: (usize, usize), i: usize) -> bool {
    let (d1, d2) = DIRS[i];
    let Some((c1, c2)) = get_chars(grid, p, i) else {
        return false;
    };
    let both_filled = POINT.contains(&c1) && POINT.contains(&c2);
    both_filled && can_connect(d1, c1) && can_connect(d2, c2)
}

/// A tile could be of this value
fn try_tile_option(grid: &Vec<Vec<char>>, p: (usize, usize), i: usize) -> bool {
    let (d1, d2) = DIRS[i];
    let Some((c1, c2)) = get_chars(grid, p, i) else {
        return false;
    };
    let b1 = c1 == '.' || can_connect(d1, c1);
    let b2 = c2 == '.' || can_connect(d2, c2);
    b1 && b2
}

fn get_tile_options(grid: &Vec<Vec<char>>, p: (usize, usize)) -> Vec<char> {
    POINT
        .iter()
        .copied()
        .enumerate()
        .filter(|(i, _)| try_tile_option(grid, p, *i))
        .map(|(_, c)| c)
        .collect()
}

enum ResolveStatus {
    Resolved(char),
    Open,
    Contradiction,
}

fn resolve_tile(grid: &Vec<Vec<char>>, p: (usize, usize)) -> ResolveStatus {
    assert!(grid[p.0][p.1] == '.');

    let mut must = POINT
        .iter()
        .copied()
        .enumerate()
        .filter(|(i, _)| try_tile_must(grid, p, *i))
        .map(|(_, c)| c);

    let first = must.next();

    if must.next().is_some() {
        return ResolveStatus::Contradiction;
    }

    if let Some(c) = first {
        return ResolveStatus::Resolved(c);
    }

    let options = get_tile_options(grid, p);

    match options.len() {
        0 => ResolveStatus::Contradiction,
        1 => ResolveStatus::Resolved(options[0]),
        _ => ResolveStatus::Open,
    }
}

fn get_damaged(grid: &Vec<Vec<char>>) -> HashSet<(usize, usize)> {
    grid.iter()
        .enumerate()
        .flat_map(|(i, r)| {
            r.iter()
                .enumerate()
                .filter(|(_, c)| **c == '.')
                .map(|(j, _)| (i, j))
                .collect::<Vec<_>>()
        })
        .collect()
}

fn rollback(grid: &mut Vec<Vec<char>>, changed: &mut HashSet<(usize, usize)>) {
    for p in changed.iter() {
        grid[p.0][p.1] = '.';
    }
}

/// Propagate deductions. Returns false on contradiction (grid restored).
/// Everything written is recorded in `changed` so callers can undo it.
fn fill_traces(
    grid: &mut Vec<Vec<char>>,
    starting: HashSet<(usize, usize)>,
    changed: &mut HashSet<(usize, usize)>,
) -> bool {
    let mut damaged: HashSet<(usize, usize)> = starting
        .into_iter()
        .filter(|p| grid[p.0][p.1] == '.')
        .collect();
    let mut resolved: HashSet<(usize, usize)> = HashSet::new();

    loop {
        let to_update: Vec<((usize, usize), ResolveStatus)> = damaged
            .iter()
            .map(|p| (*p, resolve_tile(grid, *p)))
            .collect();

        let mut progressed = false;

        for (p, r) in &to_update {
            match r {
                ResolveStatus::Resolved(c) => {
                    grid[p.0][p.1] = *c;
                    changed.insert(*p);
                    resolved.insert(*p);
                    progressed = true;
                }
                ResolveStatus::Open => {}
                ResolveStatus::Contradiction => {
                    rollback(grid, changed);
                    return false;
                }
            }
        }

        if !progressed {
            break;
        }
        damaged.retain(|p| !resolved.contains(p));
    }

    true
}

/// True if the resolved traces contain a fully closed component.
/// A component with any open end (pointing at a '.') is still in play.
fn has_closed_cycle(grid: &Vec<Vec<char>>) -> bool {
    let is_trace = |c: char| POINT.contains(&c);
    let mut seen: HashSet<(usize, usize)> = HashSet::new();

    for i in 0..grid.len() {
        for j in 0..grid[i].len() {
            if !is_trace(grid[i][j]) || seen.contains(&(i, j)) {
                continue;
            }

            let mut q = VecDeque::new();
            q.push_back((i, j));
            seen.insert((i, j));
            let mut open = false;

            while let Some(p) = q.pop_front() {
                let ci = POINT.iter().position(|c| *c == grid[p.0][p.1]).unwrap();
                for d in [DIRS[ci].0, DIRS[ci].1] {
                    match add_point(p, d).and_then(|np| get_char(grid, np).map(|c| (np, c))) {
                        Some((np, c)) if is_trace(c) => {
                            if seen.insert(np) {
                                q.push_back(np);
                            }
                        }
                        Some((_, '.')) => open = true,
                        _ => {}
                    }
                }
            }

            if !open {
                return true;
            }
        }
    }
    false
}

/// All trace tiles form exactly one connected component
/// (they are cycles by construction, so one component == one circuit).
fn is_single_circuit(grid: &Vec<Vec<char>>) -> bool {
    let start = (0..grid.len())
        .flat_map(|i| (0..grid[i].len()).map(move |j| (i, j)))
        .find(|&p| POINT.contains(&grid[p.0][p.1]));

    let Some(start) = start else { return false };

    let total: usize = grid.iter().flatten().filter(|c| POINT.contains(c)).count();

    let mut seen = HashSet::new();
    let mut q = VecDeque::new();
    q.push_back(start);
    seen.insert(start);

    while let Some(p) = q.pop_front() {
        let ci = POINT.iter().position(|c| *c == grid[p.0][p.1]).unwrap();
        for d in [DIRS[ci].0, DIRS[ci].1] {
            if let Some(np) = add_point(p, d) {
                let c = grid[np.0][np.1];
                if POINT.contains(&c) && connects_from(grid[p.0][p.1], d) && seen.insert(np) {
                    q.push_back(np);
                }
            }
        }
    }

    seen.len() == total
}

fn flood_fill(
    grid: &Vec<Vec<char>>,
    start: (usize, usize),
    seen: &mut HashSet<(usize, usize)>,
) -> HashSet<(usize, usize)> {
    const CARDINAL: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

    let mut group: HashSet<(usize, usize)> = HashSet::new();
    let mut queue: VecDeque<(usize, usize)> = VecDeque::new();

    queue.push_back(start);

    while let Some(p) = queue.pop_front() {
        seen.insert(p);
        group.insert(p);

        for dp in CARDINAL {
            let Some(np) = add_point(p, dp) else { continue };
            let Some(c) = get_char(grid, np) else {
                continue;
            };

            if c != '.' || seen.contains(&np) {
                continue;
            }
            queue.push_back(np);
        }
    }

    group
}

fn make_groups(grid: &Vec<Vec<char>>) -> Vec<HashSet<(usize, usize)>> {
    let mut groups: Vec<HashSet<(usize, usize)>> = Vec::new();
    let mut seen: HashSet<(usize, usize)> = HashSet::new();

    for i in 0..grid.len() {
        for j in 0..grid[i].len() {
            if grid[i][j] != '.' || seen.contains(&(i, j)) {
                continue;
            }
            groups.push(flood_fill(grid, (i, j), &mut seen));
        }
    }

    groups
}

/// Enumerate every valid completion of this group, rejecting any that
/// closes a cycle while damaged tiles remain elsewhere on the board.
fn enumerate_group(
    grid: &mut Vec<Vec<char>>,
    group: &HashSet<(usize, usize)>,
    solved: &mut Vec<Vec<(usize, usize, char)>>,
) {
    let unresolved: Vec<(usize, usize)> = group
        .iter()
        .copied()
        .filter(|p| grid[p.0][p.1] == '.')
        .collect();

    if unresolved.is_empty() {
        if has_closed_cycle(grid) && !get_damaged(grid).is_empty() {
            return; // closed a loop while other groups are still open — dead
        }
        solved.push(group.iter().map(|&p| (p.0, p.1, grid[p.0][p.1])).collect());
        return;
    }

    // guess the most-constrained tile first
    let p = *unresolved
        .iter()
        .min_by_key(|p| get_tile_options(grid, **p).len())
        .unwrap();

    let mut changed: HashSet<(usize, usize)> = HashSet::new();

    for o in get_tile_options(grid, p) {
        grid[p.0][p.1] = o;
        changed.insert(p);

        let mut check_set: HashSet<_> = unresolved.iter().copied().collect();
        check_set.remove(&p);

        if fill_traces(grid, check_set, &mut changed) {
            enumerate_group(grid, group, solved);
        }

        rollback(grid, &mut changed);
        changed.clear();
    }
}

/// Pick one solution per group; the final combination must be a single circuit.
fn combine(
    grid: &mut Vec<Vec<char>>,
    solutions: &[Vec<Vec<(usize, usize, char)>>],
    gi: usize,
) -> bool {
    if gi == solutions.len() {
        return is_single_circuit(grid);
    }
    for sol in &solutions[gi] {
        for &(i, j, c) in sol {
            grid[i][j] = c;
        }

        // prune: this combination closed a loop before the board was done
        let dead =
            gi + 1 < solutions.len() && has_closed_cycle(grid) && !get_damaged(grid).is_empty();

        if !dead && combine(grid, solutions, gi + 1) {
            return true;
        }

        for &(i, j, _) in sol {
            grid[i][j] = '.';
        }
    }
    false
}

fn cost(grid: &Vec<Vec<char>>) -> usize {
    let mut total = 0;
    for (i, r) in grid.iter().enumerate() {
        for (j, c) in r.iter().enumerate() {
            if let Some(k) = POINT.iter().position(|ch| ch == c) {
                total += COST[k] * (1 + i + 1000 * j);
            }
        }
    }
    total
}

fn prnt(grid: &Vec<Vec<char>>) {
    let mut s = String::new();
    for r in grid {
        for c in r {
            s.push(*c);
        }
        s.push('\n');
    }
    print!("{}", s);
}

fn main() {
    let input = "
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
";
    let input = read_to_string("../input/day09.txt").unwrap();

    let mut grid: Vec<Vec<char>> = input
        .split('\n')
        .filter(|l| !l.is_empty())
        .map(|l| l.chars().collect())
        .collect();

    // Part 1: pure constraint propagation
    let damaged = get_damaged(&grid);
    fill_traces(&mut grid, damaged, &mut HashSet::new());
    prnt(&grid);
    println!("Part 1: {}", cost(&grid));

    // Part 2: enumerate each group, then combine
    let groups = make_groups(&grid);

    let mut group_solutions: Vec<Vec<Vec<(usize, usize, char)>>> = Vec::new();
    for g in &groups {
        let mut solved = Vec::new();
        enumerate_group(&mut grid, g, &mut solved);
        println!("group of {} tiles -> {} solutions", g.len(), solved.len());
        group_solutions.push(solved);
    }

    if !combine(&mut grid, &group_solutions, 0) {
        println!("NO SOLUTION FOUND");
        return;
    }

    prnt(&grid);
    println!("Part 2: {}", cost(&grid));
}

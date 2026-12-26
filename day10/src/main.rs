use std::collections::HashSet;
use std::fs::read_to_string;
mod minheap;
use minheap::MinHeap;

const DIRS: [(isize, isize); 4] = [(-1, 0), (0, 1), (1, 0), (0, -1)];
const BLOCKED: char = '#';
const ROBOT: char = '@';
const SHELTER: char = 'S';
const FREE: char = '.';

struct Board(Vec<Vec<char>>);

impl std::fmt::Debug for Board {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        let mut string = String::new();

        for r in &self.0 {
            for c in r {
                string.push(*c);
            }
            string.push('\n');
        }

        f.write_str(&string)
    }
}

impl Board {
    fn add_point(&self, p: (usize, usize), d: (isize, isize)) -> Option<((usize, usize), char)> {
        fn add(a: usize, b: isize) -> Option<usize> {
            let ap = isize::try_from(a).ok()?;
            (ap + b).try_into().ok()
        }

        let b = add(p.0, d.0)?;
        let c = add(p.1, d.1)?;

        let x = b < self.0.len();
        let y = self.0.get(b).is_some_and(|l| c < l.len());

        match (x, y) {
            (true, true) => Some(((b, c), self.0[b][c])),
            _ => None,
        }
    }

    fn get(&self, p: (usize, usize)) -> Option<char> {
        self.0.get(p.0).and_then(|l| l.get(p.1)).copied()
    }

    fn get_all(&self, condition: char) -> Vec<(usize, usize)> {
        let mut result = Vec::new();

        for (i, r) in self.0.iter().enumerate() {
            for (j, c) in r.iter().enumerate() {
                if *c == condition {
                    result.push((i, j));
                }
            }
        }

        result
    }

    fn distance_to_shelter(&self, p: (usize, usize)) -> Option<usize> {
        let mut heap: MinHeap<((usize, usize), char)> = MinHeap::default();
        let mut seen: HashSet<(usize, usize)> = HashSet::default();

        heap.push(0, (p, ROBOT));

        while let Some((cost, (v, ch))) = heap.pop() {
            if ch == SHELTER {
                return Some(cost);
            }

            for d in DIRS {
                let Some((new_p, new_ch)) = self.add_point(v, d) else {
                    continue;
                };

                if new_ch != BLOCKED && !seen.contains(&new_p) {
                    heap.push(cost + 1, (new_p, new_ch));
                }
            }

            seen.insert(v);
        }

        None
    }

    fn distance_map(&self) -> Vec<Vec<usize>> {
        let shelters = self.get_all(SHELTER);

        let mut distances: Vec<Vec<usize>> = self
            .0
            .iter()
            .map(|l| l.iter().map(|_| usize::MAX).collect())
            .collect();

        for shelter in shelters {
            let mut heap: MinHeap<(usize, usize)> = MinHeap::default();

            heap.push(0, shelter);

            while let Some((priority, point)) = heap.pop() {
                distances[point.0][point.1] = priority;

                for d in DIRS {
                    let Some((new_point, ch)) = self.add_point(point, d) else {
                        continue;
                    };

                    if ch == BLOCKED {
                        continue;
                    }

                    // if priority < distances[value.0][value.1] && self.0[value.0][value.1] != BLOCKED {
                    // }
                    if priority + 1 < distances[new_point.0][new_point.1] {
                        heap.push(priority + 1, new_point);
                    }
                }
            }
        }

        distances
    }

    fn parallel_to_shelter(&self, p: Vec<(usize, usize)>) -> Option<usize> {
        struct State {
            pub moves: usize,
            pub robots: Vec<((usize, usize), char)>,
        }

        let distances = self.distance_map();

        let priority_heuristic = |state: &State| -> usize {
            state.moves
                + (state
                    .robots
                    .iter()
                    .map(|(p, _)| distances[p.0][p.1])
                    .max()
                    .unwrap_or(0))
        };

        let heap_to_set = |state: &State| -> Vec<(usize, usize)> {
            state.robots.iter().map(|&(p, _)| p).collect()
        };

        let is_final =
            |state: &State| -> bool { state.robots.iter().all(|(_, ch)| *ch == SHELTER) };

        let mut heap: MinHeap<State> = MinHeap::default();
        let mut seen: HashSet<Vec<(usize, usize)>> = HashSet::default();

        let initial = State {
            moves: 0,
            robots: p.into_iter().map(|v| (v, ROBOT)).collect(),
        };

        heap.push(priority_heuristic(&initial), initial);

        let mut best_moves = usize::MAX;
        let mut best_priority = usize::MAX;

        while let Some((priority, state)) = heap.pop() {
            if is_final(&state) {
                if state.moves < best_moves {
                    best_moves = state.moves;
                    best_priority = priority;
                    dbg!(best_moves);
                }
                continue;
            }

            if (state.moves >= best_moves) || (priority >= best_priority) {
                continue;
            }

            seen.insert(heap_to_set(&state));

            for d in DIRS {
                let new_state = State {
                    moves: state.moves + 1,
                    robots: state
                        .robots
                        .iter()
                        .map(|&(p, c)| {
                            self.add_point(p, d)
                                .and_then(|(p1, c1)| (c1 != BLOCKED).then_some((p1, c1)))
                                .unwrap_or((p, c))
                        })
                        .collect(),
                };

                if state.robots == new_state.robots {
                    continue;
                }

                if !seen.contains(&heap_to_set(&new_state)) {
                    heap.push(priority_heuristic(&new_state), new_state);
                }
            }
        }

        (best_moves < usize::MAX).then_some(best_moves)
    }
}

fn pt1(boards: &[Board]) -> usize {
    let mut cost_total = 1;

    for b in boards {
        let robots = b.get_all(ROBOT);

        let mut cost_region = 0;
        for r in robots {
            cost_region += b
                .distance_to_shelter(r)
                .expect("Should always find shelter");
        }
        cost_total *= cost_region;
    }

    cost_total
}

fn pt2(boards: &[Board]) -> usize {
    let mut cost_total = 1;

    for b in boards {
        let robots = b.get_all(ROBOT);
        dbg!(cost_total);

        cost_total *= b
            .parallel_to_shelter(robots)
            .expect("Should always find shelter");
    }

    cost_total
}

fn main() {
    let input = read_to_string("input.txt").unwrap();

    let boards: Vec<Board> = input
        .split("\n\n")
        .filter(|e| !e.is_empty())
        .map(|v| {
            Board(
                v.split('\n')
                    .filter(|e| !e.is_empty())
                    .map(|e| e.chars().collect())
                    .collect(),
            )
        })
        .collect();

    println!("Part 1: {}", pt1(&boards));
    println!("Part 2: {}", pt2(&boards));

    // dbg!(boards);
}

use std::collections::HashSet;
use std::fs::read_to_string;
mod minheap;
use minheap::{MinHeap, State};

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

    fn get_all_robots(&self) -> Vec<(usize, usize)> {
        let mut result = Vec::new();

        for (i, r) in self.0.iter().enumerate() {
            for (j, c) in r.iter().enumerate() {
                if *c == ROBOT {
                    result.push((i, j));
                }
            }
        }

        result
    }

    fn distance_to_shelter(&self, p: (usize, usize)) -> Option<usize> {
        let mut heap: MinHeap<State<((usize, usize), char)>> = MinHeap::default();
        let mut seen: HashSet<(usize, usize)> = HashSet::default();

        heap.push(State {
            cost: 0,
            value: (p, ROBOT),
        });

        while let Some(State {
            cost,
            value: (v, ch),
        }) = heap.pop()
        {
            if ch == SHELTER {
                return Some(cost);
            }

            for d in DIRS {
                let Some((new_p, new_ch)) = self.add_point(v, d) else {
                    continue;
                };

                if new_ch != BLOCKED && !seen.contains(&new_p) {
                    heap.push(State {
                        cost: cost + 1,
                        value: (new_p, new_ch),
                    })
                }
            }

            seen.insert(v);
        }

        None
    }

    fn parallel_to_shelter(&self, p: Vec<(usize, usize)>) -> Option<usize> {
        fn heap_to_set(h: &Vec<((usize, usize), char)>) -> Vec<(usize, usize)> {
            h.iter().map(|&(p, _)| p).collect()
        }

        let mut heap: MinHeap<State<Vec<((usize, usize), char)>>> = MinHeap::default();
        let mut seen: HashSet<Vec<(usize, usize)>> = HashSet::default();

        heap.push(State {
            cost: 0,
            value: p.into_iter().map(|v| (v, ROBOT)).collect(),
        });

        while let Some(State {
            cost,
            value: values,
        }) = heap.pop()
        {
            if values.iter().all(|(_, ch)| *ch == SHELTER) {
                return Some(cost);
            }

            seen.insert(heap_to_set(&values));

            for d in DIRS {
                let new_values = values
                    .iter()
                    .map(|&(p, c)| {
                        self.add_point(p, d)
                            .and_then(|(p1, c1)| (c1 != BLOCKED).then_some((p1, c1)))
                            .unwrap_or((p, c))
                    })
                    .collect::<Vec<_>>();

                if values == new_values {
                    continue;
                }

                if !seen.contains(&heap_to_set(&new_values)) {
                    heap.push(State {
                        cost: cost + 1,
                        value: new_values,
                    })
                }
            }
        }

        None
    }
}

fn pt1(boards: &[Board]) -> usize {
    let mut cost_total = 1;

    for b in boards {
        let robots = b.get_all_robots();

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
        let robots = b.get_all_robots();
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

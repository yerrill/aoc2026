mod datastructs;
mod grid;

use std::collections::{HashMap, HashSet};
use std::fs::read_to_string;

use crate::datastructs::MinHeap;
use crate::grid::{Cardinal, GridCalcs, opposite};

const STARTING: char = 'T';
const RECURSIONS: u8 = 8;

/// The door in the middle of each side of a `size` x `size` room
const fn doors(size: usize) -> [((usize, usize), Cardinal); 4] {
    let mid = size / 2;

    [
        ((0, mid), Cardinal::North),
        ((mid, 0), Cardinal::West),
        ((size - 1, mid), Cardinal::South),
        ((mid, size - 1), Cardinal::East),
    ]
}

struct MapSet {
    recursive: RecursiveMap,
    mundane: MundaneMap,
}

impl MapSet {
    fn from_str(input: &str) -> (char, Self) {
        let (idx, rec, mun) = input
            .split_once("\n\n")
            .and_then(|(i, s)| s.split_once("\n\n").and_then(|(r, m)| Some((i, r, m))))
            .unwrap();

        let idx = idx.trim_prefix("Room \"").chars().next().unwrap();

        let recursive = RecursiveMap::from_str(rec);
        let mundane = MundaneMap::from_str(mun);

        (idx, Self { recursive, mundane })
    }
}

struct RecursiveMap(Vec<Vec<char>>);

impl RecursiveMap {
    fn from_str(input: &str) -> Self {
        Self(
            input
                .split('\n')
                .filter(|l| !l.is_empty())
                .map(|l| l.chars().collect())
                .collect(),
        )
    }
}

struct MundaneMap(Vec<Vec<bool>>);

impl MundaneMap {
    fn from_str(input: &str) -> Self {
        Self(
            input
                .split('\n')
                .filter(|l| !l.is_empty())
                .map(|l| l.chars().map(|c| c == '.').collect())
                .collect(),
        )
    }

    /// Steps to go from just inside one door to just outside another
    fn exit_distances(&self) -> HashMap<(Cardinal, Cardinal), usize> {
        let mut distances: HashMap<(Cardinal, Cardinal), usize> = HashMap::new();

        let get = |i: usize, j: usize| -> Option<&bool> { self.0.get(i).and_then(|r| r.get(j)) };
        let tools = GridCalcs { get };

        for (from_point, from_dir) in doors(self.0.len()) {
            for (to_point, to_dir) in doors(self.0.len()) {
                if from_point == to_point {
                    continue;
                }

                tools
                    .dijkstra(from_point, to_point, |(_, _), (_, p)| p.then_some(1))
                    .map(|cost| distances.insert((from_dir, to_dir), cost + 1));
            }
        }

        distances
    }
}

fn dijkstra(
    start: ((usize, usize), &char, Cardinal),
    end: ((usize, usize), &char, Cardinal),
    map: &[Vec<char>],
    distances: &HashMap<(char, Cardinal, Cardinal), usize>,
) -> Option<usize> {
    let get = |i: usize, j: usize| -> Option<&char> { map.get(i).and_then(|r| r.get(j)) };
    let tools = GridCalcs { get };

    let mut heap: MinHeap<((usize, usize), &char, Cardinal)> = MinHeap::default();
    let mut seen: HashSet<((usize, usize), Cardinal)> = HashSet::new();

    let mut best: Option<usize> = None;

    heap.push(0, start);

    while let Some((from_cost, (from_point, from_map, from_dir))) = heap.pop() {
        if best.is_some_and(|b| b <= from_cost) {
            break;
        }

        if seen.contains(&(from_point, from_dir)) {
            continue;
        }
        seen.insert((from_point, from_dir));

        // The exit cost depends on the side we entered the last room from, so the
        // first arrival isn't necessarily the cheapest way out
        if from_point == end.0 {
            if let Some(exit_cost) = distances.get(&(*from_map, from_dir, end.2)) {
                let total = from_cost + exit_cost;
                best = Some(best.map_or(total, |b| b.min(total)));
            }
        }

        for (to_point, to_map, to_dir) in tools.cardinals(from_point).into_iter().flatten() {
            if seen.contains(&(to_point, to_dir)) {
                continue;
            }

            let incoming = opposite(to_dir);
            if let Some(cost) = distances.get(&(*from_map, from_dir, to_dir)) {
                heap.push(from_cost + cost, (to_point, to_map, incoming));
            }
        }
    }

    best
}

fn recursive_distances(maps: HashMap<char, MapSet>) -> usize {
    let mut distances: HashMap<(char, Cardinal, Cardinal), usize> = maps
        .iter()
        .map(|(k, v)| {
            v.mundane
                .exit_distances()
                .into_iter()
                .map(|(k1, v1)| ((*k, k1.0, k1.1), v1))
                .collect::<Vec<_>>()
        })
        .flatten()
        .collect();

    for _ in 0..=RECURSIONS {
        let mut new_distances: HashMap<(char, Cardinal, Cardinal), usize> = HashMap::new();

        for (name, map_set) in &maps {
            let recursive = &map_set.recursive.0;
            let mut room_distances: HashMap<(Cardinal, Cardinal), usize> = HashMap::new();

            for (from_point, from_dir) in doors(recursive.len()) {
                for (to_point, to_dir) in doors(recursive.len()) {
                    if from_point == to_point {
                        continue;
                    }

                    let from_map = recursive[from_point.0][from_point.1];
                    let to_map = recursive[to_point.0][to_point.1];

                    if let Some(cost) = dijkstra(
                        (from_point, &from_map, from_dir),
                        (to_point, &to_map, to_dir),
                        recursive,
                        &distances,
                    ) {
                        room_distances.insert((from_dir, to_dir), cost);
                    }
                }
            }

            new_distances.extend(
                room_distances
                    .into_iter()
                    .map(|((from_dir, to_dir), cost)| ((*name, from_dir, to_dir), cost)),
            );
        }

        distances = new_distances;
    }

    distances[&(STARTING, Cardinal::West, Cardinal::East)] - 1
}

fn main() {
    let input: HashMap<char, MapSet> = read_to_string("input.txt")
        .unwrap()
        .split("\n\n\n")
        .map(MapSet::from_str)
        .collect();

    println!("Part 1: {}", recursive_distances(input));
}

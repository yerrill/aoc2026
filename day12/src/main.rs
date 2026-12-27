mod grid;

use grid::Dirs;
use std::collections::HashMap;
use std::fs::read_to_string;

const SIZE: usize = 19;
const TILE_ENTRY: usize = SIZE / 2;
const INPUT: &str = "input.txt";
const STARTING: char = 'T';
const RECURSIONS: u8 = 8;
const START: Dirs = Dirs::West;
const END: Dirs = Dirs::East;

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

struct RecursiveMap([[char; SIZE]; SIZE]);

impl RecursiveMap {
    fn from_str(input: &str) -> Self {
        Self(
            input
                .split('\n')
                .filter(|l| !l.is_empty())
                .map(|l| l.chars().collect::<Vec<_>>().try_into().unwrap())
                .collect::<Vec<_>>()
                .try_into()
                .unwrap(),
        )
    }
}

struct MundaneMap([[bool; SIZE]; SIZE]);

impl MundaneMap {
    fn from_str(input: &str) -> Self {
        Self(
            input
                .split('\n')
                .filter(|l| !l.is_empty())
                .map(|l| {
                    l.chars()
                        .map(|c| c == '.')
                        .collect::<Vec<_>>()
                        .try_into()
                        .unwrap()
                })
                .collect::<Vec<_>>()
                .try_into()
                .unwrap(),
        )
    }

    // fn dijkstra(&self, start: (usize, usize), end: (usize, usize)) -> usize {
    //     todo!()
    // }

    // fn exit_distances(&self) -> [((Dirs, Dirs), usize); 12] {
    //     const POINT_PAIRS: [((usize, usize), (usize, usize)); 12] = {
    //         const DOORS: [(usize, usize); 4] = [
    //             (0, TILE_ENTRY),
    //             (TILE_ENTRY, 0),
    //             (SIZE - 1, TILE_ENTRY),
    //             (TILE_ENTRY, SIZE - 1),
    //         ];
    //         [
    //             (DOORS[0], DOORS[1]),
    //             (DOORS[0], DOORS[2]),
    //             (DOORS[0], DOORS[3]),
    //             (DOORS[1], DOORS[0]),
    //             (DOORS[1], DOORS[2]),
    //             (DOORS[1], DOORS[3]),
    //             (DOORS[2], DOORS[0]),
    //             (DOORS[2], DOORS[1]),
    //             (DOORS[2], DOORS[3]),
    //             (DOORS[3], DOORS[0]),
    //             (DOORS[3], DOORS[1]),
    //             (DOORS[3], DOORS[2]),
    //         ]
    //     };
    //
    //     POINT_PAIRS
    //         .iter()
    //         .map(|&(p1, p2)| self.dijkstra(p1, p2))
    //         .collect()
    // }
}

fn main() {
    let input: HashMap<char, MapSet> = read_to_string("input.txt")
        .unwrap()
        .split("\n\n\n")
        .map(MapSet::from_str)
        .collect();
}

use crate::datastructs::MinHeap;
use std::collections::HashSet;

#[derive(PartialEq, Eq, Hash, Clone, Copy, Debug)]
pub enum Cardinal {
    North,
    East,
    South,
    West,
}

impl Cardinal {
    const fn idx(&self) -> usize {
        match self {
            Self::North => 0,
            Self::East => 1,
            Self::South => 2,
            Self::West => 3,
        }
    }
    const fn delta(&self) -> (isize, isize) {
        match self {
            Self::North => (-1, 0),
            Self::East => (0, 1),
            Self::South => (1, 0),
            Self::West => (0, -1),
        }
    }
    const fn all() -> [Self; 4] {
        [Self::North, Self::East, Self::South, Self::West]
    }
}

pub fn opposite(dir: Cardinal) -> Cardinal {
    match dir {
        Cardinal::North => Cardinal::South,
        Cardinal::East => Cardinal::West,
        Cardinal::South => Cardinal::North,
        Cardinal::West => Cardinal::East,
    }
}

pub struct GridCalcs<'a, T, G>
where
    T: 'a,
    G: Fn(usize, usize) -> Option<&'a T>,
{
    pub get: G,
}

impl<'a, T, G> GridCalcs<'a, T, G>
where
    T: 'a,
    G: Fn(usize, usize) -> Option<&'a T>,
{
    pub fn add_point(&self, p: (usize, usize), d: (isize, isize)) -> Option<((usize, usize), &T)> {
        fn add(a: usize, b: isize) -> Option<usize> {
            let ap = isize::try_from(a).ok()?;
            (ap + b).try_into().ok()
        }

        let b = add(p.0, d.0)?;
        let c = add(p.1, d.1)?;

        (self.get)(b, c).and_then(|v| Some(((b, c), v)))
    }

    pub fn cardinals(&self, p: (usize, usize)) -> [Option<((usize, usize), &T, Cardinal)>; 4] {
        let mut vals: [Option<((usize, usize), &T, Cardinal)>; 4] = [None; 4];

        for dir in Cardinal::all() {
            vals[dir.idx()] = self.add_point(p, dir.delta()).map(|(a, b)| (a, b, dir));
        }

        vals
    }

    /// `cost_func` -- |(from_position, &T), (to_position, &T)| -> Option<cost>
    pub fn dijkstra(
        &self,
        start: (usize, usize),
        end: (usize, usize),
        cost_func: impl Fn(((usize, usize), &T), ((usize, usize), &T)) -> Option<usize>,
    ) -> Option<usize> {
        let mut heap: MinHeap<(usize, usize, &T)> = MinHeap::default();
        let mut seen: HashSet<(usize, usize)> = HashSet::default();

        (self.get)(start.0, start.1).map(|t| heap.push(0, (start.0, start.1, t)));

        while let Some((from_cost, (from_i, from_j, from_value))) = heap.pop() {
            if (from_i, from_j) == end {
                return Some(from_cost);
            }

            seen.insert((from_i, from_j));

            for ((to_i, to_j), to_value, _) in self.cardinals((from_i, from_j)).iter().flatten() {
                if seen.contains(&(*to_i, *to_j)) {
                    continue;
                }

                cost_func(((from_i, from_j), from_value), ((*to_i, *to_j), to_value))
                    .map(|cost| heap.push(cost + from_cost, (*to_i, *to_j, to_value)));
            }
        }

        None
    }
}

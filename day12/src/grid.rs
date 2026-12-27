use std::collections::VecDeque;

const DIRS: [(isize, isize); 4] = [(-1, 0), (0, 1), (1, 0), (0, -1)];

pub enum Dirs {
    North = 0,
    East = 1,
    South = 2,
    West = 3,
}

pub struct Board<'a, T>(&'a [&'a [T]]);

impl<'a, T> Board<'a, T> {
    pub fn add_point(&self, p: (usize, usize), d: (isize, isize)) -> Option<((usize, usize), &T)> {
        fn add(a: usize, b: isize) -> Option<usize> {
            let ap = isize::try_from(a).ok()?;
            (ap + b).try_into().ok()
        }

        let b = add(p.0, d.0)?;
        let c = add(p.1, d.1)?;

        let x = b < self.0.len();
        let y = self.0.get(b).is_some_and(|l| c < l.len());

        match (x, y) {
            (true, true) => Some(((b, c), &self.0[b][c])),
            _ => None,
        }
    }

    pub fn cardinals(&self, p: (usize, usize)) -> [Option<((usize, usize), &T)>; 4] {
        let mut vals: [Option<((usize, usize), &T)>; 4] = [None; 4];

        for dir in 0..4 {
            vals[dir] = self.add_point(p, DIRS[dir]);
        }

        vals
    }

    pub fn dijkstra(&self, start: (usize, usize), end: (usize, usize)) -> Option<usize> {
        todo!()
    }
}

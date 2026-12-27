#![allow(unused)]

use std::cmp::Ordering;

/// Inclusive Integer Range
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct IntRange(pub isize, pub isize);

impl IntRange {
    pub fn len(&self) -> isize {
        self.1 - self.0 + 1
    }
    pub fn intersection(self, other: Self) -> Option<Self> {
        let lower = self.0.max(other.0);
        let upper = self.1.min(other.1);
        (lower <= upper).then_some(Self(lower, upper))
    }

    pub fn union(self, other: Self) -> [Option<Self>; 2] {
        match (
            self.1.checked_add(1).map_or(false, |value| value < other.0),
            other.1.checked_add(1).map_or(false, |value| value < self.0),
        ) {
            (true, _) => [Some(self), Some(other)],
            (_, true) => [Some(other), Some(self)],
            (false, false) => [Some(Self(self.0.min(other.0), self.1.max(other.1))), None],
        }
    }

    pub fn difference(self, other: Self) -> [Option<Self>; 2] {
        match (
            other.0.cmp(&self.0),
            other.1.cmp(&self.1),
            self.0.cmp(&other.1),
            other.0.cmp(&self.1),
        ) {
            // Other is entirely before self
            (_, _, Ordering::Greater, _) => [Some(self), None],
            // Other is entirely after self
            (_, _, _, Ordering::Greater) => [Some(self), None],
            // Other covers self
            (Ordering::Less | Ordering::Equal, Ordering::Greater | Ordering::Equal, _, _) => {
                [None, None]
            }
            // Other removes the left part of self
            (Ordering::Less | Ordering::Equal, Ordering::Less, _, _) => {
                [Some(Self(other.1 + 1, self.1)), None]
            }
            // Other removes the right part of self
            (Ordering::Greater, Ordering::Greater | Ordering::Equal, _, _) => {
                [Some(Self(self.0, other.0 - 1)), None]
            }
            // Other is contained by self, splitting it into two
            (Ordering::Greater, Ordering::Less, _, _) => [
                Some(Self(self.0, other.0 - 1)),
                Some(Self(other.1 + 1, self.1)),
            ],
        }
    }
}

impl std::fmt::Debug for IntRange {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "[{}, {}]", self.0, self.1)
    }
}
pub fn merge_ranges(mut ranges: Vec<IntRange>) -> Vec<IntRange> {
    ranges.sort_unstable();
    let mut new_ranges: Vec<IntRange> = Vec::new();

    for range in ranges {
        if let Some(last) = new_ranges.pop() {
            new_ranges.extend(last.union(range).iter().flatten());
        } else {
            new_ranges.push(range);
        }
    }

    new_ranges
}

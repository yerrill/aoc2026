use std::cmp::{Ordering, Reverse};
use std::collections::BinaryHeap;

pub struct State<T> {
    pub cost: usize,
    pub value: T,
}

impl<T: PartialEq> PartialEq for State<T> {
    fn eq(&self, other: &Self) -> bool {
        self.cost.eq(&other.cost) && self.value.eq(&other.value)
    }
}

impl<T: Eq> Eq for State<T> {}

impl<T: Ord> PartialOrd for State<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(
            // self.cost
            //     .cmp(&other.cost)
            //     .then_with(|| self.value.cmp(&other.value)),
            self.cmp(other),
        )
    }
}

impl<T: Ord> Ord for State<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.cost.cmp(&other.cost)
        // .then_with(|| self.value.cmp(&other.value))
    }
}

pub struct MinHeap<T: Ord>(BinaryHeap<Reverse<T>>);

impl<T: Ord> MinHeap<T> {
    pub fn new() -> Self {
        Self(BinaryHeap::new())
    }

    pub fn push(&mut self, item: T) {
        self.0.push(Reverse(item));
    }

    pub fn pop(&mut self) -> Option<T> {
        self.0.pop().map(|Reverse(item)| item)
    }

    pub fn peek(&self) -> Option<&T> {
        self.0.peek().map(|Reverse(item)| item)
    }
}

impl<T: Ord> Default for MinHeap<T> {
    fn default() -> Self {
        Self::new()
    }
}

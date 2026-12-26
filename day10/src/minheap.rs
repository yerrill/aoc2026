use std::cmp::Ordering;
use std::collections::BinaryHeap;

struct State<T> {
    pub priority: usize,
    pub value: T,
}

impl<T> PartialEq for State<T> {
    fn eq(&self, other: &Self) -> bool {
        self.priority.eq(&other.priority)
    }
}

impl<T> Eq for State<T> {}

impl<T> PartialOrd for State<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<T> Ord for State<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        // Reversed ordering for MinHeap
        other.priority.cmp(&self.priority)
    }
}

pub struct MinHeap<T>(BinaryHeap<State<T>>);

impl<T> MinHeap<T> {
    pub fn new() -> Self {
        Self(BinaryHeap::new())
    }

    pub fn push(&mut self, priority: usize, value: T) {
        self.0.push(State { priority, value });
    }

    pub fn pop(&mut self) -> Option<(usize, T)> {
        self.0
            .pop()
            .map(|State { priority, value }| (priority, value))
    }

    pub fn peek(&self) -> Option<(usize, &T)> {
        self.0
            .peek()
            .map(|State { priority, value }| (*priority, value))
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }
}

impl<T> Default for MinHeap<T> {
    fn default() -> Self {
        Self::new()
    }
}

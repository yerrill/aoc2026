mod ranges;

use crate::ranges::{IntRange, merge_ranges};
use std::fs::read_to_string;

#[derive(Debug)]
struct Instruction {
    op: Operation,
    con: Condition,
}

impl Instruction {
    fn from_line(line: &str) -> Self {
        let rest = line.strip_prefix("acc = ").expect("Requires \"acc = \"");

        let (rest, con): (&str, Condition) =
            rest.split_once(" if acc ")
                .map_or((rest, Condition::None), |(r, c)| {
                    match (c.strip_prefix("< "), c.strip_prefix("> ")) {
                        (Some(num), None) => (r, Condition::Lt(num.parse().unwrap())),
                        (None, Some(num)) => (r, Condition::Gt(num.parse().unwrap())),
                        _ => panic!("Invalid condition"),
                    }
                });

        let op: Operation = match (rest.strip_prefix("acc + "), rest.strip_suffix(" - acc")) {
            (Some(num), None) => Operation::Add(num.parse().unwrap()),
            (None, Some(num)) => Operation::Sub(num.parse().unwrap()),
            _ => panic!("Invalid statement"),
        };

        Self { op, con }
    }

    fn run(&self, acc: isize) -> isize {
        if self.con.check(acc) {
            self.op.run(acc)
        } else {
            acc
        }
    }
    fn inverse(&self, range: IntRange) -> [Option<IntRange>; 2] {
        let masked = self.con.as_range();
        let unmasked = self.con.complement();

        [
            masked.intersection(self.op.inverse(range)),
            unmasked.and_then(|m| m.intersection(range)),
        ]
    }
}

#[derive(Debug)]
enum Operation {
    Add(isize),
    Sub(isize),
}

impl Operation {
    fn run(&self, acc: isize) -> isize {
        match self {
            Self::Add(n) => acc + n,
            Self::Sub(n) => n - acc,
        }
    }

    fn inverse(&self, range: IntRange) -> IntRange {
        match self {
            Self::Add(n) => IntRange(range.0 - *n, range.1 - *n),
            Self::Sub(n) => IntRange(*n - range.1, *n - range.0),
        }
    }
}

#[derive(Debug)]
enum Condition {
    Lt(isize),
    Gt(isize),
    None,
}

impl Condition {
    fn check(&self, acc: isize) -> bool {
        match self {
            Self::Lt(num) => acc < *num,
            Self::Gt(num) => acc > *num,
            Self::None => true,
        }
    }

    fn as_range(&self) -> IntRange {
        match self {
            Self::Lt(num) => IntRange(isize::MIN, num - 1),
            Self::Gt(num) => IntRange(num + 1, isize::MAX),
            Self::None => IntRange(isize::MIN, isize::MAX),
        }
    }

    fn complement(&self) -> Option<IntRange> {
        match self {
            Self::Lt(num) => Some(IntRange(*num, isize::MAX)),
            Self::Gt(num) => Some(IntRange(isize::MIN, *num)),
            Self::None => None,
        }
    }
}

fn apply_instructions(start: isize, instructions: &[Instruction]) -> isize {
    instructions.iter().fold(start, |acc, e| e.run(acc))
}

fn invert_instructions(target: isize, instructions: &[Instruction]) -> isize {
    let mut ranges: Vec<IntRange> = Vec::from([IntRange(target, target)]);

    for inst in instructions.iter().rev() {
        let mut new_ranges: Vec<IntRange> = Vec::new();

        for range in ranges {
            new_ranges.extend(inst.inverse(range).iter().flatten());
        }

        ranges = merge_ranges(new_ranges);
    }

    ranges.iter().map(|r| r.len()).sum()
}

fn main() {
    let input: Vec<Instruction> = read_to_string("input.txt")
        .unwrap()
        .split('\n')
        .filter(|l| !l.is_empty())
        .map(Instruction::from_line)
        .collect();

    let init = 2026;

    let pt1 = apply_instructions(init, &input);

    println!("Part 1: {pt1}");

    let pt2 = invert_instructions(init, &input);

    println!("Part 2: {pt2}");
}

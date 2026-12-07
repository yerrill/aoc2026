use std::collections::HashSet;
use std::fs::read_to_string;

#[derive(Debug)]
enum Op {
    Num(u32),
    Mul(u32),
    Div(u32),
    Map(u32, u32),
    Oct,
    Bac,
}

fn repack(value: u32, base: u32, application: impl Fn(u32) -> u32) -> u32 {
    let mut remainder = value;
    let mut count = 0;
    let mut new = 0;

    while remainder > 0 {
        let digit = application(remainder % base);
        new += digit * 10u32.pow(count);
        count += 1;
        remainder /= base;
    }

    if value == 0 {
        new = application(value);
    }

    new
}

impl Op {
    fn apply(&self, value: u32) -> u32 {
        match self {
            Self::Num(n) => (value * 10) + n,
            Self::Mul(n) => value * n,
            Self::Div(n) => value / n,
            Self::Map(n, m) => repack(value, 10, |d| {
                if *n == 0 && d == 0 {
                    *m
                } else if d == *n {
                    *m
                } else {
                    d
                }
            }),
            Self::Oct => repack(value, 8, |i| i),
            Self::Bac => value / 10,
        }
    }
}

fn dfs_1(ops: &[Op], number: u32, set: &mut HashSet<u32>, depth: u8) {
    set.insert(number);

    if depth == 0 {
        return;
    }

    for op in ops {
        let new_number = op.apply(number);
        dfs_1(ops, new_number, set, depth - 1);
    }
}

fn dfs_2(ops: &[Op], number: u32, set: &mut HashSet<u32>) {
    set.insert(number);

    for op in ops {
        let new_number = op.apply(number);
        if new_number <= 9999 && !set.contains(&new_number) {
            dfs_2(ops, new_number, set);
        }
    }
}

fn main() {
    let input = read_to_string("input.txt").unwrap();
    // let input = "[9] [*9] [/2] [1->9] [oct] [bksp]".to_string();

    let operations: Vec<Op> = input
        .replace("\n", "")
        .split(" ")
        .map(|e| {
            let val = e.replace("[", "").replace("]", "");

            if &val[0..1] == "*" {
                Op::Mul(val[1..].parse().unwrap())
            } else if &val[0..1] == "/" {
                Op::Div(val[1..].parse().unwrap())
            } else if val.contains("->") {
                let (a, b) = val.split_once("->").unwrap();
                Op::Map(a.parse().unwrap(), b.parse().unwrap())
            } else if val == "oct" {
                Op::Oct
            } else if val == "bksp" {
                Op::Bac
            } else {
                Op::Num(val.parse().unwrap())
            }
        })
        .collect();

    // Part 1
    let mut reachable = HashSet::new();
    dfs_1(&operations, 0, &mut reachable, 3);
    let sum: u32 = reachable.iter().sum();
    println!("Part 1: {sum}");

    // Part 2
    let mut reachable = HashSet::new();
    dfs_2(&operations, 0, &mut reachable);
    let sum: u32 = reachable.iter().sum();
    println!("Part 2: {}", sum);
}

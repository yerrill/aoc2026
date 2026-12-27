use std::collections::HashSet;
use std::fs::read_to_string;

#[derive(Debug)]
enum Instruction {
    Add(isize, Option<Condition>),
    Sub(isize, Option<Condition>),
}

impl Instruction {
    fn from_line(line: &str) -> Self {
        let rest = line.strip_prefix("acc = ").expect("Requires \"acc = \"");

        let (rest, condition): (&str, Option<Condition>) = rest
            .split_once(" if acc ")
            .and_then(
                |(r, c)| match (c.strip_prefix("< "), c.strip_prefix("> ")) {
                    (Some(num), None) => Some((r, Some(Condition::Lt(num.parse().unwrap())))),
                    (None, Some(num)) => Some((r, Some(Condition::Gt(num.parse().unwrap())))),
                    _ => panic!("Invalid condition"),
                },
            )
            .unwrap_or((rest, None));

        match (rest.strip_prefix("acc + "), rest.strip_suffix(" - acc")) {
            (Some(num), None) => Self::Add(num.parse().unwrap(), condition),
            (None, Some(num)) => Self::Sub(num.parse().unwrap(), condition),
            _ => panic!("Invalid statement"),
        }
    }

    fn run(&self, acc: isize) -> isize {
        match self {
            Self::Add(num, Some(con)) => {
                if con.run(acc) {
                    acc + num
                } else {
                    acc
                }
            }
            Self::Add(num, None) => acc + num,
            Self::Sub(num, Some(con)) => {
                if con.run(acc) {
                    num - acc
                } else {
                    acc
                }
            }
            Self::Sub(num, None) => num - acc,
        }
    }

    fn reverse(&self, set: HashSet<isize>) -> HashSet<isize> {
        let mut new_set: HashSet<isize> = HashSet::new();

        let mut add_value = |v| {
            if set.contains(&self.run(v)) {
                new_set.insert(v);
            }
        };

        for &res in &set {
            let transformed = match self {
                Self::Add(num, _) => res - num,
                Self::Sub(num, _) => num - res,
            };

            add_value(transformed);

            match self {
                Self::Add(_, Some(_)) | Self::Sub(_, Some(_)) => {
                    add_value(res);
                }
                _ => {}
            }
        }

        new_set
    }
}

#[derive(Debug)]
enum Condition {
    Lt(isize),
    Gt(isize),
}

impl Condition {
    fn run(&self, acc: isize) -> bool {
        match self {
            Self::Lt(num) => acc < *num,
            Self::Gt(num) => acc > *num,
        }
    }
}

fn apply_instructions(start: isize, instructions: &[Instruction]) -> isize {
    instructions.iter().fold(start, |acc, e| e.run(acc))
}

fn main() {
    let input: Vec<Instruction> = read_to_string("input.txt")
        .unwrap()
        .split('\n')
        .filter(|l| !l.is_empty())
        .map(|l| Instruction::from_line(l))
        .collect();

    let init = 2026;

    let pt1 = apply_instructions(init, &input);

    println!("Part 1: {pt1}");

    let pt2 = input
        .iter()
        .enumerate()
        .rev()
        .fold(HashSet::from([init]), |acc, (i, e)| {
            dbg!(i);
            e.reverse(acc)
        });

    dbg!(&pt2);

    println!("Part 2: {}", pt2.len());
}
// acc = acc + 48 if acc < 460
// acc = 1538 - acc
// acc = 2109 - acc if acc > 1055
// acc = acc + 513
// acc = acc + -8 if acc > 1554
// acc = 3937 - acc
// acc = 4773 - acc if acc > 2385
// acc = acc + 1 if acc > 2380
// acc = 4765 - acc if acc < 2382
// acc = acc + -1 if acc < 2384
// acc = 4769 - acc if acc < 2385
// acc = acc + -359
//
// 2026
// 2385 = (2026) - -359
// 2384 = 4769 - (2385) || 2385 = 2385

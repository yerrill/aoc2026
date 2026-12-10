use std::fs::read_to_string;
mod constraint;
use constraint::ConstraintSolver;

#[derive(Debug, PartialEq)]
enum Rule {
    Abs(String, f64, f64),
    Rel(String, f64, f64, String),
    Bet(String, String, String),
}

impl Rule {
    fn to_constraints(&self, is: &mut ConstraintSolver, js: &mut ConstraintSolver) {
        match self {
            Self::Abs(s, i, j) => {
                is.add_constraint(vec![(s.clone(), 1.0)], *i);
                js.add_constraint(vec![(s.clone(), 1.0)], *j);
            }
            Self::Rel(f, di, dj, t) => {
                is.add_constraint(vec![(f.clone(), 1.0), (t.clone(), -1.0)], *di);
                js.add_constraint(vec![(f.clone(), 1.0), (t.clone(), -1.0)], *dj);
            }
            Self::Bet(m, f, t) => {
                is.add_constraint(
                    vec![(m.clone(), 2.0), (f.clone(), -1.0), (t.clone(), -1.0)],
                    0.0,
                );
                js.add_constraint(
                    vec![(m.clone(), 2.0), (f.clone(), -1.0), (t.clone(), -1.0)],
                    0.0,
                );
            }
        }
    }
}

fn main() {
    let input = read_to_string("../input/day07.txt").unwrap();

    let input_parsed: Vec<Rule> = input
        .split('\n')
        .filter(|e| !e.is_empty())
        .map(|e| {
            let (object, rest) = e.split_once(" is ").unwrap();

            let absolute = |k: &str, v: &str| {
                const PREFIX: &str = "at ";
                if v.starts_with(PREFIX) {
                    let r = v.trim_prefix(PREFIX);
                    let (i, j) = r.split_once(",").unwrap();
                    Some(Rule::Abs(
                        k.to_owned(),
                        i.parse().unwrap(),
                        j.parse().unwrap(),
                    ))
                } else {
                    None
                }
            };

            let relative = |k: &str, v: &str| {
                const INFIX: &str = " from ";
                if v.contains(INFIX) {
                    let (coords, obj) = v.split_once(INFIX).unwrap();
                    let (i, j) = coords.split_once(",").unwrap();
                    Some(Rule::Rel(
                        k.to_owned(),
                        i.parse().unwrap(),
                        j.parse().unwrap(),
                        obj.to_owned(),
                    ))
                } else {
                    None
                }
            };

            let between = |k: &str, v: &str| {
                const PREFIX: &str = "between ";
                if v.starts_with(PREFIX) {
                    let r = v.trim_prefix(PREFIX);
                    let (obj_1, obj_2) = r.split_once(" and ").unwrap();
                    Some(Rule::Bet(k.to_owned(), obj_1.to_owned(), obj_2.to_owned()))
                } else {
                    None
                }
            };

            let mut checks = [
                absolute(object, rest),
                relative(object, rest),
                between(object, rest),
            ]
            .into_iter()
            .filter(|c| c.is_some())
            .flatten();

            let result = checks.next().unwrap();
            assert!(checks.next().is_none());
            result
        })
        .collect();

    let mut ics = ConstraintSolver::new();
    let mut jcs = ConstraintSolver::new();

    for r in input_parsed {
        r.to_constraints(&mut ics, &mut jcs);
    }

    ics.reduce();
    jcs.reduce();

    // print!("{:?}", ics);
    // print!("{:?}", jcs);

    const PT1: &str = "SHOVEL";
    const PT2: &str = "X";

    println!(
        "Part 1: {:.0?},{:.0?}",
        ics.get(PT1).unwrap(),
        jcs.get(PT1).unwrap()
    );
    println!(
        "Part 2: {:.0?},{:.0?}",
        ics.get(PT2).unwrap(),
        jcs.get(PT2).unwrap()
    );
}

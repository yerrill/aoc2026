use std::fs::read_to_string;

#[derive(Debug, PartialEq)]
enum Rule {
    Abs(String, f64, f64),
    Rel(String, f64, f64, String),
    Bet(String, String, String),
}

impl Rule {
    fn key(&self) -> &str {
        match self {
            Self::Abs(k, ..) => &k,
            Self::Rel(k, ..) => &k,
            Self::Bet(k, ..) => &k,
        }
    }

    fn is_absolute(&self) -> bool {
        matches!(self, Self::Abs(..))
    }
}

#[derive(Debug)]
struct Rules(pub Vec<Rule>);

impl From<Vec<Rule>> for Rules {
    fn from(value: Vec<Rule>) -> Self {
        Rules(value)
    }
}

impl FromIterator<Rule> for Rules {
    fn from_iter<I: IntoIterator<Item = Rule>>(iter: I) -> Self {
        let mut v = Vec::new();
        v.extend(iter);
        Self(v)
    }
}

impl Rules {
    fn new() -> Self {
        Self(Vec::new())
    }
    fn find(&self, k: &str) -> Option<&Rule> {
        self.0.iter().find(|e| e.key() == k)
    }

    fn contains_key(&self, k: &str) -> bool {
        self.find(k).is_some()
    }

    fn len(&self) -> usize {
        self.0.len()
    }
}

fn between_middle(key: &String, end_1: &Rule, end_2: &Rule) -> Option<Rule> {
    if let (Rule::Abs(_, x1, y1), Rule::Abs(_, x2, y2)) = (end_1, end_2) {
        // if (x1 + x2) % 2 == 0 && (y1 + y2) % 2 == 0 {
        //     Some(Rule::Abs(key.clone(), (x1 + x2) / 2, (y1 + y2) / 2))
        // } else {
        //     None
        // }
        Some(Rule::Abs(key.clone(), (x1 + x2) / 2.0, (y1 + y2) / 2.0))
    } else {
        panic!("Shouldnt get here");
    }
}

fn between_end(key: &String, end: &Rule, mid: &Rule) -> Option<Rule> {
    if let (Rule::Abs(_, xm, ym), Rule::Abs(_, xe, ye)) = (mid, end) {
        let x = 2.0 * xm - xe;
        let y = 2.0 * ym - ye;

        // if x % 2 == 0 && x % 2 == 0 {
        //     Some(Rule::Abs(key.clone(), x, y))
        // } else {
        //     None
        // }
        Some(Rule::Abs(key.clone(), x, y))
    } else {
        panic!("Shouldnt get here");
    }
}

fn resolve_rule(resolved: &Rules, rule: Rule) -> Rule {
    match &rule {
        Rule::Abs(..) => rule,
        Rule::Rel(k, i, j, dep) => {
            if let Some(Rule::Abs(_, x, y)) = resolved.find(&dep) {
                Rule::Abs(k.clone(), x + i, y + j)
            } else {
                rule
            }
        }
        Rule::Bet(k, dep_1, dep_2) => {
            let result = match (
                resolved.find(&k),
                resolved.find(&dep_1),
                resolved.find(&dep_2),
            ) {
                (_, Some(e1), Some(e2)) => between_middle(k, e1, e2),
                (Some(m), Some(e), _) => between_end(&dep_2, e, m),
                (Some(m), _, Some(e)) => between_end(&dep_1, e, m),
                _ => None,
            };

            result.unwrap_or(rule)
        }
    }
}
fn resolve(mut input: Rules) -> (Rules, Rules) {
    let mut resolved: Rules = input.0.extract_if(.., |v| v.is_absolute()).collect();
    let mut unresolved: Rules = input.0.extract_if(.., |v| !v.is_absolute()).collect();
    let mut temp: Vec<Rule>;

    assert!(input.len() == 0);

    let mut last_unresolved_len = unresolved.len();

    loop {
        // dbg!(&resolved);
        unresolved = unresolved
            .0
            .into_iter()
            .map(|e| resolve_rule(&resolved, e))
            .collect();

        temp = unresolved.0.extract_if(.., |e| e.is_absolute()).collect();

        // move filter later, just checking for now
        for i in &temp {
            if let Some(v) = resolved.find(i.key()) {
                assert!(v == i, "Attempted to overwrite {v:?} with {i:?}");
            }
        }

        resolved.0.extend(temp);

        if last_unresolved_len == unresolved.len() {
            break;
        }
        last_unresolved_len = unresolved.len();
    }

    // assert!(
    //     unresolved.len() == 0,
    //     "Unresolved should be empty: {unresolved:?}"
    // );
    dbg!(resolved.len(), unresolved.len());

    (resolved, unresolved)
}

fn preprocess(mut input: Rules) -> Rules {
    let new_rules: Vec<Rule> = input
        .0
        .iter()
        .flat_map(|e| match &e {
            Rule::Abs(..) => None,
            Rule::Rel(k, i, j, d) => Some(Rule::Rel(d.clone(), -i, -j, k.clone())),
            Rule::Bet(..) => None,
        })
        .collect();

    input.0.extend(new_rules);
    input
}

fn main() {
    let input = "
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";

    let input = read_to_string("../input/day07.txt").unwrap();

    let mut input_parsed: Rules = input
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

    dbg!(input_parsed.len());
    input_parsed = preprocess(input_parsed);
    dbg!(input_parsed.len());
    // dbg!(&input_parsed);

    let (resolved, unresolved) = resolve(input_parsed);
    dbg!(&resolved, &unresolved);

    let find = |k: &str| resolved.0.iter().find(|e| e.key() == k);

    println!("Part 1: {:?}", find("SHOVEL"));
    println!("Part 2: {:?}", find("X"));
    // dbg!(unresolved);
}

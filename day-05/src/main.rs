use lib::*;
use std::collections::{HashSet, VecDeque};
use std::str::FromStr;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Op {
    Append(usize),
    Mult(usize),
    Divide(usize),
    Swap(char, char),
    Oct,
    Bksp,
}

impl FromStr for Op {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim_matches(|c| c == '[' || c == ']');
        let mut chars = s.chars();
        let first = chars
            .next()
            .ok_or("invalid button: missing first character")?;
        Ok(match first {
            'o' => Self::Oct,
            'b' => Self::Bksp,
            '*' => Self::Mult(chars.next().ok_or("missing number on mult op")? as usize - 48),
            '/' => Self::Divide(chars.next().ok_or("missing number on divide op")? as usize - 48),
            c => match chars.next() {
                None => Self::Append(c as usize - 48),
                Some('-') => Self::Swap(c, chars.nth(1).ok_or("missing secodn number on swap op")?),
                Some(_) => return Err("invalid button sequence"),
            },
        })
    }
}

impl Op {
    fn apply(&self, to: usize) -> usize {
        match self {
            Op::Append(a) => to * 10 + a,
            Op::Mult(a) => to * a,
            Op::Divide(a) => to / a,
            Op::Swap(a, b) => to
                .to_string()
                .replace(*a, &b.to_string())
                .parse()
                .expect("swap op: parse after replace"),
            Op::Oct => format!("{:o}", to)
                .parse()
                .expect("op oct: parse to number"),
            Op::Bksp if to < 10 => 0,
            Op::Bksp => {
                let s = to.to_string();
                s.as_str()[..s.len() - 1]
                    .parse()
                    .expect("bksp op: parse after trim")
            }
        }
    }
}

fn main() {
    let input: String = lib::read_input!();

    let ops = input
        .split(" ")
        .map(Op::from_str)
        .collect::<Result<Vec<_>, _>>()
        .expect("op parsing");

    p1!(find_combinations(&ops, 3).into_iter().sum::<usize>());
    p2!(find_combinations(&ops, usize::MAX)
        .into_iter()
        .sum::<usize>());
}

fn find_combinations(ops: &[Op], max_ops: usize) -> Vec<usize> {
    assert!(max_ops > 1);

    let mut combs = HashSet::new();
    let mut next = VecDeque::from([(0, 1)]);

    while let Some((v, depth)) = next.pop_front() {
        if depth > max_ops {
            continue;
        }
        for op in ops {
            let r = op.apply(v);
            if r == v || r > 9999 {
                continue;
            }
            if combs.insert(r) {
                next.push_back((r, depth + 1));
            }
        }
    }

    combs.into_iter().collect()
}

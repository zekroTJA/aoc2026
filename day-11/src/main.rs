use lib::*;
use std::ops::RangeInclusive;
use std::str::FromStr;

#[derive(Debug)]
enum Operation {
    Add(isize),
    Sub(isize),
}

impl FromStr for Operation {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.starts_with("acc + ") {
            return Ok(Self::Add(
                s.trim_start_matches("acc + ")
                    .parse()
                    .map_err(|err| format!("invalid operation value: {err}"))?,
            ));
        }
        if s.ends_with(" - acc") {
            return Ok(Self::Sub(
                s.trim_end_matches(" - acc")
                    .parse()
                    .map_err(|err| format!("invalid operation value: {err}"))?,
            ));
        }
        Err(format!("invalid operation type: {s}"))
    }
}

impl Operation {
    fn apply(&self, acc: isize) -> isize {
        match self {
            Operation::Add(x) => acc + x,
            Operation::Sub(x) => x - acc,
        }
    }

    fn apply_reversed(&self, acc: isize) -> isize {
        match self {
            Operation::Add(x) => acc - x,
            Operation::Sub(x) => x - acc,
        }
    }

    fn apply_reversed_range(&self, range: RangeInclusive<isize>) -> RangeInclusive<isize> {
        match self {
            Operation::Add(_) => {
                self.apply_reversed(*range.start())..=self.apply_reversed(*range.end())
            }
            Operation::Sub(_) => {
                self.apply_reversed(*range.end())..=self.apply_reversed(*range.start())
            }
        }
    }
}

#[derive(Debug)]
enum Condition {
    None,
    Smaller(isize),
    Larger(isize),
}

impl FromStr for Condition {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim_start_matches("acc ");
        let (typ, rest) = s
            .split_once(" ")
            .ok_or_else(|| format!("invalid condition format: {s}"))?;
        let val = rest
            .parse()
            .map_err(|err| format!("invalid condition value: {err}"))?;
        match typ {
            ">" => Ok(Self::Larger(val)),
            "<" => Ok(Self::Smaller(val)),
            c => Err(format!("invalid condition type: {c}")),
        }
    }
}

impl Condition {
    fn matches(&self, acc: isize) -> bool {
        match self {
            Self::None => true,
            Self::Larger(x) => acc > *x,
            Self::Smaller(x) => acc < *x,
        }
    }
}

#[derive(Debug)]
struct Instruction {
    op: Operation,
    cond: Condition,
}

impl FromStr for Instruction {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim_start_matches("acc = ");
        Ok(match s.split_once(" if ") {
            None => Self {
                op: s.parse()?,
                cond: Condition::None,
            },
            Some((op, cond)) => Self {
                op: op.parse()?,
                cond: cond.parse()?,
            },
        })
    }
}

impl Instruction {
    fn apply(&self, acc: isize) -> isize {
        if !self.cond.matches(acc) { acc } else { self.op.apply(acc) }
    }
}

fn main() {
    let input: String = lib::read_input!();
    let instructions = input
        .lines()
        .map(Instruction::from_str)
        .collect::<Result<Vec<_>, _>>()
        .expect("parse instructions");

    p1!(apply_instructions(&instructions, 2026));
    p2!(find_locations(&instructions, 2026));
}

fn apply_instructions(instructions: &[Instruction], start: isize) -> isize {
    instructions.iter().fold(start, |acc, i| i.apply(acc))
}

fn merge_ranges(mut ranges: Vec<RangeInclusive<isize>>) -> Vec<RangeInclusive<isize>> {
    ranges.sort_unstable_by_key(|r| *r.start());

    let mut merged: Vec<RangeInclusive<isize>> = Vec::with_capacity(ranges.len());
    for r in ranges {
        if let Some(last) = merged.last_mut() {
            if *r.start() <= *last.end() + 1 {
                if r.end() > last.end() {
                    *last = *last.start()..=*r.end()
                }
                continue;
            }
        }
        merged.push(r);
    }

    merged
}

fn find_locations(instructions: &[Instruction], id: isize) -> usize {
    let mut locations = vec![id..=id];

    for i in instructions.iter().rev() {
        let mut new_accs = Vec::new();
        for range in locations {
            if range.is_empty() {
                continue;
            }
            let (start, end) = (*range.start(), *range.end());
            let before = i.op.apply_reversed_range(range);
            match i.cond {
                Condition::None => {
                    new_accs.push(before);
                }
                Condition::Smaller(x) => {
                    new_accs.push(*before.start()..=(*before.end()).min(x - 1));
                    new_accs.push(start.max(x)..=end);
                }
                Condition::Larger(x) => {
                    new_accs.push((*before.start()).max(x + 1)..=*before.end());
                    new_accs.push(start..=end.min(x));
                }
            };
        }
        locations = merge_ranges(new_accs);
    }

    locations
        .iter()
        .map(|r| (r.end() - r.start() + 1) as usize)
        .sum()
}

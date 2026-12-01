use lib::*;
use std::collections::HashMap;

fn main() {
    let input: String = lib::read_input!();

    let ids = input
        .lines()
        .map(str::parse::<usize>)
        .collect::<Result<Vec<_>, _>>()
        .expect("parse ids");

    let mut occurences = HashMap::new();
    for id in ids {
        occurences.entry(id).and_modify(|v| *v += 1).or_insert(1);
    }

    let mut occurences = occurences.into_iter().collect::<Vec<_>>();
    occurences.sort_by_key(|&(_, v)| v);

    let p1 = occurences
        .iter()
        .rev()
        .take(3)
        .fold(1, |acc, (v, _)| acc * v);

    let p2 = occurences.iter().take(3).fold(1, |acc, (v, _)| acc * v);

    p1!(p1);
    p2!(p2);
}

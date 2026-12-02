use lib::*;
use std::collections::HashMap;

const COLORS: &str = "roygbv";

fn main() {
    let input: String = lib::read_input!();

    p1!(calc_travel_distance(&input).expect("p1"));
    p2!(rearranged_distance(&input));
}

fn calc_travel_distance<S: AsRef<str>>(instructions: S) -> Option<usize> {
    let mut iter = COLORS.chars().cycle().enumerate().skip(1);
    let mut last_idx = 0;
    for instruction in instructions.as_ref().chars() {
        last_idx = iter.find(|&(_, ch)| ch == instruction)?.0;
    }
    Some(last_idx)
}

fn rearranged_distance<S: AsRef<str>>(instructions: S) -> usize {
    let distribution = instructions
        .as_ref()
        .chars()
        .fold(HashMap::new(), |mut map, v| {
            map.entry(v).and_modify(|c| *c += 1).or_insert(1);
            map
        });

    let mut distance = 0;
    let mut last = 'r';
    for c in COLORS
        .chars()
        .rev()
        .cycle()
        .skip(COLORS.len() - 1)
        .take(COLORS.len())
    {
        dbg!(c);
        if let Some(count) = distribution.get(&c) {
            distance += count * 6 - (6 - color_distance(last, c));
            last = c;
        }
    }

    distance
}

fn color_distance(from: char, to: char) -> usize {
    if from == to {
        return COLORS.len();
    }
    COLORS
        .chars()
        .cycle()
        .skip_while(|&c| c != from)
        .enumerate()
        .find(|&(_, c)| c == to)
        .expect("c")
        .0
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_calc_travel_distance() {
        assert_eq!(Some(16), calc_travel_distance("obbvb"));
        assert_eq!(Some(11), calc_travel_distance("roygbv"));
        assert_eq!(Some(30), calc_travel_distance("vbgyor"));
        assert_eq!(Some(35), calc_travel_distance("vvvvvv"));
    }

    #[test]
    fn test_rearrange() {
        assert_eq!(32, rearranged_distance("rybryb")); // rrbbyy  6 6 4 6 4 6 → 32 | 12 10 10
        assert_eq!(33, rearranged_distance("vrvbvg")); // rvvvbg  6 5 6 6 5 5 → 33 | 6 17 5 5
        assert_eq!(55, rearranged_distance("groovyyoyo")); // rvgyyyoooo
        assert_eq!(103, rearranged_distance("roygbvroygbvroygbv"));
    }

    #[test]
    fn test_color_distance() {
        // roygbv
        assert_eq!(6, color_distance('r', 'r'));
        assert_eq!(5, color_distance('r', 'v'));
        assert_eq!(5, color_distance('y', 'o'));
        assert_eq!(1, color_distance('y', 'g'));
        assert_eq!(2, color_distance('y', 'b'));
        assert_eq!(2, color_distance('b', 'r'));
    }
}

use lib::*;

fn main() {
    let input: String = lib::read_input!();
    let mut lines = input.lines();

    let seed = get_value(&mut lines);
    let start: usize = get_value(&mut lines).parse().expect("parse start");
    let length: usize = get_value(&mut lines).parse().expect("length start");

    assert_eq!(
        get_password(seed, start, length),
        get_password_2(seed, start, length)
    );
    p1!(get_password_2(seed, start, length));
    p2!(get_password_2(seed, 100000000000000 + start, length));
}

fn get_value<'a, I: Iterator<Item = &'a str>>(mut iter: I) -> &'a str {
    iter.next()
        .expect("line")
        .split_once(": ")
        .expect("split")
        .1
}

fn get_password(seed: &str, start: usize, length: usize) -> String {
    let start = start - 1;

    let mut pw = String::with_capacity(length + start);
    pw.push_str(seed);

    for n in 0.. {
        let chars = pw[n..2 * n + 1].chars().rev().collect::<Vec<_>>();
        for c in chars {
            pw.push(c);
        }
        if pw.len() >= start + length {
            break;
        }
    }

    pw[start..start + length].to_string()
}

fn get_password_2(seed: &str, start: usize, length: usize) -> String {
    let start = start - 1;

    let mut res = String::with_capacity(length);

    for i in start..start + length {
        res.push(get_c_at(seed, i));
    }

    res
}

fn get_c_at(seed: &str, index: usize) -> char {
    if index < seed.len() {
        return seed.chars().nth(index).unwrap();
    }

    let mut step = 0;
    let mut password_len = seed.len();
    while password_len <= index {
        password_len += step;
        step += 1;
    }

    let tail_length = password_len - step + 1;
    let index = index - tail_length;

    get_c_at(seed, 2 * step - index - 4)
}

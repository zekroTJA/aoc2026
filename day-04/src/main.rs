use lib::*;
use std::fmt;

fn main() {
    let input: String = lib::read_input!();

    let p1 = input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .fold(0, |acc, v| acc + fill_barcode(v));
    p1!(p1);

    let p2 = fill_barcode(&input.replace("\n", ""));
    p2!(p2);
}

fn fill_barcode(code: &str) -> usize {
    if all_same_characters(code.chars()) || only_one_character(code.chars()) {
        return 1;
    }

    let mut buf = Vec::with_capacity(code.len());
    for c in code.chars() {
        buf.push(c);
        if check_repetition(code, &buf) {
            return buf.len();
        }
    }

    code.len()
}

struct ModifyableCycleIter<T> {
    inner: Vec<T>,
    curr: usize,
}

impl<T> ModifyableCycleIter<T> {
    pub fn new<S: Into<Vec<T>>>(s: S) -> Self {
        Self {
            inner: s.into(),
            curr: 0,
        }
    }

    pub fn set(&mut self, at: usize, v: T) {
        if at >= self.inner.len() {
            return;
        }
        self.inner[at] = v;
    }

    pub fn set_last(&mut self, v: T)
    where
        T: fmt::Debug,
    {
        let at = if self.curr == 0 { self.inner.len() - 1 } else { self.curr - 1 };
        self.set(at, v);
    }
}

impl<T> Iterator for ModifyableCycleIter<T>
where
    T: Clone,
{
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        match self.inner.get(self.curr).cloned() {
            None => None,
            Some(v) => {
                self.curr = (self.curr + 1) % self.inner.len();
                Some(v)
            }
        }
    }
}

fn check_repetition(code: &str, buf: &[char]) -> bool {
    let mut buf_iter = ModifyableCycleIter::new(buf);
    for c in code.chars() {
        let b = buf_iter.next().expect("next buf char");
        if c == '?' || c == b {
            continue;
        }
        if b == '?' {
            buf_iter.set_last(c);
            continue;
        }
        return false;
    }
    true
}

// Quick catch for codes like
// aaaaaaaaa
// ????????
// ...
fn all_same_characters<S: Iterator<Item = char>>(mut s: S) -> bool {
    let first = s.next().expect("first character");
    s.all(|c| c == first)
}

// Quick catch for codes like
// ?????a?????
// ???bb??bb?
// ...
fn only_one_character<S: Iterator<Item = char>>(s: S) -> bool {
    all_same_characters(s.filter(|&c| c != '?'))
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_check_repetition() {
        assert!(check_repetition("aaaaaaa", &['a']));
        assert!(check_repetition("abcabcabc", &['a', 'b', 'c']));
        assert!(check_repetition("ab?a?cab?", &['a', 'b', 'c']));

        assert!(!check_repetition("aaaaaaa", &['b']));
        assert!(!check_repetition("abcabcabc", &['a', 'b']));
        assert!(!check_repetition("ab?a?cab?", &['a', 'b']));
        assert!(!check_repetition("ab?a?cab?", &['a', 'c', 'b']));
    }

    #[test]
    fn test_fill_barcode() {
        assert_eq!(3, fill_barcode("rgbrgbrgbr"));
        assert_eq!(5, fill_barcode("o??v???y"));
        assert_eq!(4, fill_barcode("??bg?v??"));
        assert_eq!(1, fill_barcode("??b?????"));
        assert_eq!(1, fill_barcode("?????"));

        assert_eq!(3, fill_barcode("?vr???b")); // bvrbvrb
    }
}

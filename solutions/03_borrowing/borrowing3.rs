//! # borrowing3 — In-place slice algorithms ★
//!
//! Reference solution.

pub fn rotate_left<T>(slice: &mut [T], k: usize) {
    if slice.is_empty() {
        return;
    }
    let k = k % slice.len();
    slice[..k].reverse();
    slice[k..].reverse();
    slice.reverse();
}

pub fn partition<T>(slice: &mut [T], mut pred: impl FnMut(&T) -> bool) -> usize {
    let mut write = 0;
    for read in 0..slice.len() {
        if pred(&slice[read]) {
            slice.swap(write, read);
            write += 1;
        }
    }
    write
}

pub fn reverse_words(buf: &mut [u8]) {
    buf.reverse();
    let mut start = 0;
    for i in 0..=buf.len() {
        if i == buf.len() || buf[i] == b' ' {
            buf[start..i].reverse();
            start = i + 1;
        }
    }
}

pub fn swap_ends<T>(slice: &mut [T], n: usize) {
    assert!(2 * n <= slice.len(), "halves overlap");
    let (left, right) = slice.split_at_mut(n);
    let tail_start = right.len() - n;
    for (a, b) in left.iter_mut().zip(&mut right[tail_start..]) {
        std::mem::swap(a, b);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotate_left_cases() {
        let mut v = [1, 2, 3, 4, 5];
        rotate_left(&mut v, 2);
        assert_eq!(v, [3, 4, 5, 1, 2]);

        let mut v2 = [1, 2, 3];
        rotate_left(&mut v2, 5);
        assert_eq!(v2, [3, 1, 2]);

        let mut empty: [i32; 0] = [];
        rotate_left(&mut empty, 3);
        assert_eq!(empty, []);

        let mut single = [42];
        rotate_left(&mut single, 10);
        assert_eq!(single, [42]);
    }

    #[test]
    fn partition_evens_first() {
        let mut v = [3, 2, 5, 4, 1, 6];
        let mid = partition(&mut v, |x| x % 2 == 0);
        assert_eq!(mid, 3);
        assert!(v[..mid].iter().all(|x| x % 2 == 0));
        assert!(v[mid..].iter().all(|x| x % 2 != 0));

        let mut empty: [i32; 0] = [];
        assert_eq!(partition(&mut empty, |_| true), 0);

        let mut all_yes = [2, 4, 6];
        assert_eq!(partition(&mut all_yes, |x| x % 2 == 0), 3);

        let mut all_no = [1, 3, 5];
        assert_eq!(partition(&mut all_no, |x| x % 2 == 0), 0);
    }

    #[test]
    fn reverse_words_cases() {
        let mut buf = b"rust is fast".to_vec();
        reverse_words(&mut buf);
        assert_eq!(&buf, b"fast is rust");

        let mut single = b"hello".to_vec();
        reverse_words(&mut single);
        assert_eq!(&single, b"hello");

        let mut empty = Vec::new();
        reverse_words(&mut empty);
        assert_eq!(&empty, b"");
    }

    #[test]
    fn swap_ends_cases() {
        let mut v = [1, 2, 3, 4, 5];
        swap_ends(&mut v, 2);
        assert_eq!(v, [4, 5, 3, 1, 2]);

        let mut even = [1, 2, 3, 4];
        swap_ends(&mut even, 2);
        assert_eq!(even, [3, 4, 1, 2]);

        let mut untouched = [1, 2, 3];
        swap_ends(&mut untouched, 0);
        assert_eq!(untouched, [1, 2, 3]);
    }

    #[test]
    #[should_panic]
    fn swap_ends_rejects_overlap() {
        let mut v = [1, 2, 3];
        swap_ends(&mut v, 2);
    }
}

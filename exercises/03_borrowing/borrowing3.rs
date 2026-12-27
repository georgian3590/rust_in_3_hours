//! # borrowing3 — In-place slice algorithms ★
//!
//! All four functions mutate `&mut [T]` in place with zero heap allocation.
//! You'll practise `split_at_mut`, `slice::swap`, and `std::mem::swap`.

/// Rotate `slice` left by `k` positions in place.
/// `k` may be larger than `slice.len()`, and `slice` may be empty.
///
/// ```text
/// let mut v = [1, 2, 3, 4, 5];
/// rotate_left(&mut v, 2);
/// assert_eq!(v, [3, 4, 5, 1, 2]);
/// ```
///
/// Classic trick: reverse `[..k]`, reverse `[k..]`, then reverse all.
/// (Implement it without calling `slice::rotate_left`!)
pub fn rotate_left<T>(slice: &mut [T], k: usize) {
    todo!()
}

/// Partition `slice` in place so all elements satisfying `pred` come before
/// those that don't (order within each group does not matter).
/// Return the index of the first element that does NOT satisfy `pred`
/// (i.e. the length of the matching prefix).
pub fn partition<T>(slice: &mut [T], mut pred: impl FnMut(&T) -> bool) -> usize {
    todo!()
}

/// Reverse the order of space-separated ASCII words in a mutable byte buffer
/// in place. Words are separated by single `b' '` bytes (no leading/trailing
/// spaces in tests).
///
/// ```text
/// let mut buf = b"rust is fast".to_vec();
/// reverse_words(&mut buf);
/// assert_eq!(&buf, b"fast is rust");
/// ```
pub fn reverse_words(buf: &mut [u8]) {
    todo!()
}

/// Swap the first `n` elements with the last `n` elements using `split_at_mut`
/// and `std::mem::swap`.
/// Panics if `2 * n > slice.len()` (the two halves would overlap).
///
/// ```text
/// let mut v = [1, 2, 3, 4, 5];
/// swap_ends(&mut v, 2);
/// assert_eq!(v, [4, 5, 3, 1, 2]);
/// ```
pub fn swap_ends<T>(slice: &mut [T], n: usize) {
    todo!()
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

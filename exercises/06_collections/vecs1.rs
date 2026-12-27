//! # vecs1 — Vec and slice workout
//!
//! Part 1: **make it compile.** `append_evens` below is rejected by the borrow
//! checker (error E0502): it pushes onto `v` while iterating over it. Pushing
//! may reallocate the buffer, which would leave the iterator pointing at freed
//! memory, so Rust refuses. Fix it without changing its behaviour: collect the
//! evens first, then `extend`.
//!
//! Part 2: implement the `todo!()` functions. Prefer slice/Vec methods
//! (`retain`, `chunks`, `windows`, `sort_unstable_by`, `BinaryHeap`) over
//! hand-written index loops.
//!
//! The file won't compile until Part 1 is fixed, so start there.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashSet};

/// Append a copy of every even element to the end, in order.
///
/// ```text
/// [1, 2, 3, 4] → [1, 2, 3, 4, 2, 4]
/// ```
pub fn append_evens(v: &mut Vec<i32>) {
    for x in v.iter() {
        if x % 2 == 0 {
            v.push(*x);
        }
    }
}

/// Remove duplicates, keeping the FIRST occurrence of each value and the
/// original order. (`Vec::dedup` alone isn't enough: it only removes
/// *consecutive* duplicates.)
///
/// ```text
/// dedup_keep_order(&[3, 1, 3, 2, 1]) == [3, 1, 2]
/// ```
pub fn dedup_keep_order(xs: &[i32]) -> Vec<i32> {
    todo!()
}

/// Remove every negative number, in place, preserving order.
///
/// ```text
/// [3, -1, 0, -7, 5] → [3, 0, 5]
/// ```
pub fn remove_negatives(v: &mut Vec<i32>) {
    todo!()
}

/// Sum each consecutive chunk of `size` elements (the last chunk may be shorter).
/// `size` is always at least 1.
///
/// ```text
/// chunk_sums(&[1, 2, 3, 4, 5], 2) == [3, 7, 5]
/// ```
pub fn chunk_sums(xs: &[i32], size: usize) -> Vec<i32> {
    todo!()
}

/// The largest sum of `width` consecutive elements, or `None` if `xs` is
/// shorter than `width`. `width` is always at least 1.
///
/// ```text
/// max_window_sum(&[1, -2, 5, 4, -1], 2) == Some(9)
/// ```
pub fn max_window_sum(xs: &[i32], width: usize) -> Option<i32> {
    todo!()
}

/// The `k` largest values, largest first. Duplicates count separately.
/// If `k > xs.len()`, return everything (sorted descending).
///
/// Stretch: do it in O(n log k) with a min-heap of size k:
/// `BinaryHeap<Reverse<i32>>`, pushing each value and popping when it grows past k.
///
/// ```text
/// top_k(&[5, 1, 9, 3, 9], 3) == [9, 9, 5]
/// ```
pub fn top_k(xs: &[i32], k: usize) -> Vec<i32> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn append_evens_appends_copies_in_order() {
        let mut v = vec![1, 2, 3, 4];
        append_evens(&mut v);
        assert_eq!(v, [1, 2, 3, 4, 2, 4]);

        let mut odd = vec![1, 3];
        append_evens(&mut odd);
        assert_eq!(odd, [1, 3]);

        let mut empty: Vec<i32> = vec![];
        append_evens(&mut empty);
        assert!(empty.is_empty());
    }

    #[test]
    fn dedup_keeps_first_occurrence() {
        assert_eq!(dedup_keep_order(&[3, 1, 3, 2, 1]), [3, 1, 2]);
        assert_eq!(dedup_keep_order(&[1, 1, 1]), [1]);
        assert_eq!(dedup_keep_order(&[4, 5, 6]), [4, 5, 6]);
        assert_eq!(dedup_keep_order(&[]), Vec::<i32>::new());
    }

    #[test]
    fn dedup_is_not_just_consecutive() {
        assert_eq!(dedup_keep_order(&[1, 2, 1, 2, 2]), [1, 2]);
    }

    #[test]
    fn remove_negatives_in_place() {
        let mut v = vec![3, -1, 0, -7, 5];
        let ptr_before = v.as_ptr();
        remove_negatives(&mut v);
        assert_eq!(v, [3, 0, 5]);
        assert_eq!(v.as_ptr(), ptr_before, "should edit in place, not build a new Vec");

        let mut all_neg = vec![-1, -2];
        remove_negatives(&mut all_neg);
        assert!(all_neg.is_empty());
    }

    #[test]
    fn chunk_sums_with_short_tail() {
        assert_eq!(chunk_sums(&[1, 2, 3, 4, 5], 2), [3, 7, 5]);
        assert_eq!(chunk_sums(&[1, 2, 3], 3), [6]);
        assert_eq!(chunk_sums(&[1, 2, 3], 10), [6]);
        assert_eq!(chunk_sums(&[4, 5], 1), [4, 5]);
        assert_eq!(chunk_sums(&[], 2), Vec::<i32>::new());
    }

    #[test]
    fn max_window_sum_cases() {
        assert_eq!(max_window_sum(&[1, -2, 5, 4, -1], 2), Some(9));
        assert_eq!(max_window_sum(&[1, -2, 5, 4, -1], 5), Some(7));
        assert_eq!(max_window_sum(&[-3, -1, -2], 1), Some(-1));
        assert_eq!(max_window_sum(&[1, 2], 3), None);
        assert_eq!(max_window_sum(&[], 1), None);
    }

    #[test]
    fn top_k_largest_first() {
        assert_eq!(top_k(&[5, 1, 9, 3, 9], 3), [9, 9, 5]);
        assert_eq!(top_k(&[5, 1, 9, 3, 9], 1), [9]);
        assert_eq!(top_k(&[-5, -1, -9], 2), [-1, -5]);
    }

    #[test]
    fn top_k_edge_cases() {
        assert_eq!(top_k(&[2, 7, 4], 0), Vec::<i32>::new());
        assert_eq!(top_k(&[2, 7, 4], 10), [7, 4, 2]);
        assert_eq!(top_k(&[], 3), Vec::<i32>::new());
    }

    #[test]
    fn top_k_does_not_modify_input() {
        let data = [3, 1, 2];
        let _ = top_k(&data, 2);
        assert_eq!(data, [3, 1, 2]);
    }
}

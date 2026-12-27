//! # vecs1 — Vec and slice workout
//!
//! Reference solution.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashSet};

pub fn append_evens(v: &mut Vec<i32>) {
    // The shared borrow from `iter()` ends when `collect` returns,
    // so the mutable borrow for `extend` is fine.
    let evens: Vec<i32> = v.iter().copied().filter(|x| x % 2 == 0).collect();
    v.extend(evens);
}

pub fn dedup_keep_order(xs: &[i32]) -> Vec<i32> {
    let mut seen = HashSet::new();
    let mut out = xs.to_vec();
    // `insert` returns false if the value was already present.
    out.retain(|&x| seen.insert(x));
    out
}

pub fn remove_negatives(v: &mut Vec<i32>) {
    v.retain(|&x| x >= 0);
}

pub fn chunk_sums(xs: &[i32], size: usize) -> Vec<i32> {
    xs.chunks(size).map(|c| c.iter().sum()).collect()
}

pub fn max_window_sum(xs: &[i32], width: usize) -> Option<i32> {
    // `windows` yields nothing if xs.len() < width, so `max` returns None.
    xs.windows(width).map(|w| w.iter().sum()).max()
}

pub fn top_k(xs: &[i32], k: usize) -> Vec<i32> {
    // Min-heap holding the k largest seen so far: O(n log k) time, O(k) memory.
    // (Simpler O(n log n) alternative: copy, sort_unstable_by(|a, b| b.cmp(a)), truncate(k).)
    let mut heap = BinaryHeap::with_capacity(k + 1);
    for &x in xs {
        heap.push(Reverse(x));
        if heap.len() > k {
            heap.pop(); // drop the smallest
        }
    }
    // Ascending order of Reverse(x) is descending order of x.
    heap.into_sorted_vec().into_iter().map(|Reverse(x)| x).collect()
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

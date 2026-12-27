//! # threads1 — Parallel chunks: scoped vs 'static threads
//!
//! Split a computation across threads in the two standard ways, then compare.
//!
//! 1. `partial_sums_scoped` uses `std::thread::scope`. Threads spawned on the
//!    scope may **borrow** `data` directly: no `Arc`, no clones, no `move` of the
//!    data itself. The scope joins every thread before it returns.
//! 2. `partial_sums_arc` uses plain `std::thread::spawn`. Spawned threads must be
//!    `'static`, so they can't borrow the caller's stack. Instead each thread
//!    receives its own clone of an `Arc<Vec<u64>>` (a refcount bump, not a copy
//!    of the vector) plus the index range it is responsible for.
//! 3. `map_in_place` mutates a slice in parallel. `chunks_mut` hands out
//!    non-overlapping `&mut [i64]`, so the borrow checker can prove that no two
//!    threads alias.
//!
//! Rules for every function:
//! - The chunk length is `chunk_size(data.len(), n_threads)`. Chunk `k` covers
//!   `data[k * size .. min((k + 1) * size, len)]`, exactly like `slice::chunks`.
//! - Each chunk is processed on its **own** thread (`n_threads >= 1`).
//! - Partial results are returned in chunk order, so join the handles in the
//!   order you spawned them.
//!
//! Think about it: why can't `partial_sums_arc` take `&[u64]`? And what does
//! the scoped version save you? (Answer in the solution's comments.)

use std::sync::Arc;
use std::thread;

/// Length of each chunk when splitting `len` items over `n_threads` threads:
/// `ceil(len / n_threads)`, but never less than 1 (so `chunks` doesn't panic).
///
/// e.g. chunk_size(10, 3) == 4, chunk_size(9, 3) == 3, chunk_size(0, 4) == 1,
/// chunk_size(2, 8) == 1.
pub fn chunk_size(len: usize, n_threads: usize) -> usize {
    todo!()
}

/// Sum each chunk of `data` on its own scoped thread; return one sum per chunk.
///
/// e.g. partial_sums_scoped(&[1, 2, 3, 4, 5, 6, 7, 8, 9, 10], 3) == vec![10, 26, 19]
/// (chunks [1..=4], [5..=8], [9, 10]); an empty slice gives an empty Vec.
pub fn partial_sums_scoped(data: &[u64], n_threads: usize) -> Vec<u64> {
    todo!()
}

/// Same result as `partial_sums_scoped`, but with `thread::spawn` and an `Arc`.
/// Each thread gets an `Arc::clone(&data)` and a `start..end` range.
///
/// e.g. partial_sums_arc(Arc::new(vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10]), 3) == vec![10, 26, 19]
pub fn partial_sums_arc(data: Arc<Vec<u64>>, n_threads: usize) -> Vec<u64> {
    todo!()
}

/// Replace every element `x` with `f(x)`, one scoped thread per chunk.
/// (`fn(i64) -> i64` is a plain function pointer: `Copy`, `Send` and `'static`.)
///
/// e.g. with v = vec![1, 2, 3, 4, 5], map_in_place(&mut v, 2, |x| x * 10)
/// leaves v == vec![10, 20, 30, 40, 50].
pub fn map_in_place(data: &mut [i64], n_threads: usize, f: fn(i64) -> i64) {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one_to(n: u64) -> Vec<u64> {
        (1..=n).collect()
    }

    #[test]
    fn chunk_size_rounds_up_and_is_never_zero() {
        assert_eq!(chunk_size(10, 3), 4);
        assert_eq!(chunk_size(9, 3), 3);
        assert_eq!(chunk_size(100, 4), 25);
        assert_eq!(chunk_size(0, 4), 1);
        assert_eq!(chunk_size(2, 8), 1);
        assert_eq!(chunk_size(7, 1), 7);
    }

    #[test]
    fn scoped_partial_sums_follow_chunk_order() {
        assert_eq!(partial_sums_scoped(&one_to(10), 3), vec![10, 26, 19]);
        assert_eq!(partial_sums_scoped(&one_to(100), 4), vec![325, 950, 1575, 2200]);
    }

    #[test]
    fn scoped_handles_edge_cases() {
        assert_eq!(partial_sums_scoped(&[], 4), Vec::<u64>::new());
        assert_eq!(partial_sums_scoped(&[5, 6, 7], 8), vec![5, 6, 7]);
        assert_eq!(partial_sums_scoped(&[5, 6, 7], 1), vec![18]);
    }

    #[test]
    fn scoped_total_matches_sequential_sum() {
        let data = one_to(10_000);
        let total: u64 = partial_sums_scoped(&data, 7).iter().sum();
        assert_eq!(total, 10_000 * 10_001 / 2);
        // `data` was only borrowed, so we still own it here.
        assert_eq!(data.len(), 10_000);
    }

    #[test]
    fn arc_partial_sums_follow_chunk_order() {
        assert_eq!(partial_sums_arc(Arc::new(one_to(10)), 3), vec![10, 26, 19]);
        assert_eq!(partial_sums_arc(Arc::new(one_to(100)), 4), vec![325, 950, 1575, 2200]);
    }

    #[test]
    fn arc_handles_edge_cases() {
        assert_eq!(partial_sums_arc(Arc::new(vec![]), 4), Vec::<u64>::new());
        assert_eq!(partial_sums_arc(Arc::new(vec![5, 6, 7]), 8), vec![5, 6, 7]);
        assert_eq!(partial_sums_arc(Arc::new(vec![5, 6, 7]), 1), vec![18]);
    }

    #[test]
    fn arc_and_scoped_agree() {
        let data = one_to(1_234);
        for n in 1..=9 {
            assert_eq!(
                partial_sums_scoped(&data, n),
                partial_sums_arc(Arc::new(data.clone()), n),
                "n_threads = {n}"
            );
        }
    }

    #[test]
    fn arc_clones_are_released_after_join() {
        let data = Arc::new(one_to(50));
        let _ = partial_sums_arc(Arc::clone(&data), 5);
        // Every worker's clone was dropped when its thread finished.
        assert_eq!(Arc::strong_count(&data), 1);
    }

    #[test]
    fn map_in_place_applies_function_everywhere() {
        let mut v: Vec<i64> = (1..=10).collect();
        map_in_place(&mut v, 3, |x| x * x);
        assert_eq!(v, vec![1, 4, 9, 16, 25, 36, 49, 64, 81, 100]);

        let mut w = vec![-1, 0, 1];
        map_in_place(&mut w, 16, |x| x - 1);
        assert_eq!(w, vec![-2, -1, 0]);

        let mut empty: Vec<i64> = vec![];
        map_in_place(&mut empty, 2, |x| x + 1);
        assert!(empty.is_empty());
    }
}

//! # threads1 — Parallel chunks: scoped vs 'static threads
//!
//! Reference solution.
//!
//! Why can't `partial_sums_arc` take `&[u64]`? `thread::spawn` requires
//! `F: 'static`: the compiler can't prove the spawned thread finishes before the
//! caller's stack frame (and the slice it points into) goes away, even if we
//! join right after. `thread::scope` *does* prove it, because `scope` doesn't
//! return until every thread spawned on it has been joined. So the scoped
//! version saves: the up-front ownership (the caller keeps its `Vec`), the
//! atomic refcount traffic, and the index arithmetic (we can use `chunks`).

use std::sync::Arc;
use std::thread;

pub fn chunk_size(len: usize, n_threads: usize) -> usize {
    len.div_ceil(n_threads).max(1)
}

pub fn partial_sums_scoped(data: &[u64], n_threads: usize) -> Vec<u64> {
    let size = chunk_size(data.len(), n_threads);
    thread::scope(|s| {
        // Spawn ALL threads first (collect), then join. Joining inside the same
        // `map` would run the chunks one after another.
        let handles: Vec<_> = data
            .chunks(size)
            .map(|chunk| s.spawn(move || chunk.iter().sum::<u64>()))
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    })
}

pub fn partial_sums_arc(data: Arc<Vec<u64>>, n_threads: usize) -> Vec<u64> {
    let len = data.len();
    let size = chunk_size(len, n_threads);
    let handles: Vec<thread::JoinHandle<u64>> = (0..len)
        .step_by(size)
        .map(|start| {
            let data = Arc::clone(&data);
            let end = (start + size).min(len);
            thread::spawn(move || data[start..end].iter().sum())
        })
        .collect();
    handles.into_iter().map(|h| h.join().unwrap()).collect()
}

pub fn map_in_place(data: &mut [i64], n_threads: usize, f: fn(i64) -> i64) {
    let size = chunk_size(data.len(), n_threads);
    thread::scope(|s| {
        for chunk in data.chunks_mut(size) {
            // `move` moves the `&mut [i64]` (and the Copy fn pointer) into the thread.
            s.spawn(move || {
                for x in chunk {
                    *x = f(*x);
                }
            });
        }
    }); // implicit join of all threads; a panic in any of them re-panics here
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

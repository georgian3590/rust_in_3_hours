//! # channels1 — Fan-out, fan-in & pipelines with mpsc
//!
//! Message passing instead of shared state. Two classic shapes:
//!
//! 1. **Fan-out / fan-in** (`square_all`): `n_workers` threads each take a share
//!    of the input and `send` their results to ONE receiver. Results arrive in a
//!    nondeterministic order, so tag each with its input index and restore the
//!    original order at the end.
//! 2. **Pipeline** (`shout_pipeline`): producer thread → transform thread →
//!    the calling thread, connected by two bounded channels
//!    (`mpsc::sync_channel(2)`), so a fast producer blocks instead of buffering
//!    everything (backpressure). Each stage simply loops `for x in rx { ... }`,
//!    and shuts down by itself when its upstream `Sender` is dropped.
//!
//! The classic bug to avoid: if the receiving side keeps a `Sender` alive (the
//! original `tx` you cloned from), `rx.iter()` never ends and the test hangs.
//!
//! Concepts: `mpsc::channel`, `Sender::clone`, `mpsc::sync_channel`,
//! iteration over a `Receiver`, `drop`, moving `Sender`s/`Receiver`s into threads.

use std::sync::mpsc;
use std::thread;

/// Square every input using `n_workers` threads (`n_workers >= 1`).
/// Worker `w` handles the indices `i` with `i % n_workers == w` and sends
/// `(i, x * x)` over a shared channel. Return the squares in INPUT order.
///
/// e.g. square_all(vec![3, -2, 5], 2) == vec![9, 4, 25]
pub fn square_all(inputs: Vec<i64>, n_workers: usize) -> Vec<i64> {
    todo!()
}

/// A three-stage pipeline over bounded channels of capacity 2:
/// 1. a producer thread sends each line of `lines`, in order;
/// 2. a transform thread trims each line, drops it if it is empty, and
///    otherwise forwards it uppercased;
/// 3. the calling thread collects everything that comes out.
///
/// Order is preserved (each stage is a single thread reading a FIFO).
///
/// e.g. shout_pipeline(vec![" hi ".into(), "".into(), "rust".into()]) == vec!["HI", "RUST"]
pub fn shout_pipeline(lines: Vec<String>) -> Vec<String> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn squares_come_back_in_input_order() {
        assert_eq!(square_all(vec![3, -2, 5], 2), vec![9, 4, 25]);
        let inputs: Vec<i64> = (0..100).collect();
        let expected: Vec<i64> = inputs.iter().map(|x| x * x).collect();
        assert_eq!(square_all(inputs, 4), expected);
    }

    #[test]
    fn worker_count_does_not_change_the_result() {
        let inputs: Vec<i64> = (-20..20).rev().collect();
        let expected: Vec<i64> = inputs.iter().map(|x| x * x).collect();
        for n in [1, 2, 3, 7, 40, 100] {
            assert_eq!(square_all(inputs.clone(), n), expected, "n_workers = {n}");
        }
    }

    #[test]
    fn empty_input_terminates() {
        // Hangs forever if a Sender is still alive on the receiving side.
        assert_eq!(square_all(vec![], 3), Vec::<i64>::new());
    }

    #[test]
    fn pipeline_trims_filters_and_uppercases_in_order() {
        let lines = vec![" hi ".to_string(), "".to_string(), "rust".to_string(), "   ".to_string(), "ok".to_string()];
        assert_eq!(shout_pipeline(lines), vec!["HI", "RUST", "OK"]);
    }

    #[test]
    fn pipeline_handles_more_items_than_channel_capacity() {
        let lines: Vec<String> = (0..500).map(|i| format!("line {i}")).collect();
        let out = shout_pipeline(lines);
        assert_eq!(out.len(), 500);
        assert_eq!(out[0], "LINE 0");
        assert_eq!(out[499], "LINE 499");
    }

    #[test]
    fn pipeline_on_empty_input_terminates() {
        assert!(shout_pipeline(vec![]).is_empty());
    }
}

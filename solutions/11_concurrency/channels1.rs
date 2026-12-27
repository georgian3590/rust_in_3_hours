//! # channels1 — Fan-out, fan-in & pipelines with mpsc
//!
//! Reference solution.

use std::sync::mpsc;
use std::thread;

pub fn square_all(inputs: Vec<i64>, n_workers: usize) -> Vec<i64> {
    let (tx, rx) = mpsc::channel::<(usize, i64)>();
    for w in 0..n_workers {
        let tx = tx.clone();
        // Each worker owns its share of the input (no shared state at all).
        let share: Vec<(usize, i64)> = inputs
            .iter()
            .copied()
            .enumerate()
            .filter(|(i, _)| i % n_workers == w)
            .collect();
        thread::spawn(move || {
            for (i, x) in share {
                tx.send((i, x * x)).unwrap();
            }
        }); // this worker's Sender is dropped when the closure finishes
    }
    // Without this, `rx.iter()` would wait forever for the original Sender.
    drop(tx);

    let mut tagged: Vec<(usize, i64)> = rx.iter().collect();
    tagged.sort_unstable_by_key(|&(i, _)| i);
    tagged.into_iter().map(|(_, sq)| sq).collect()
}

pub fn shout_pipeline(lines: Vec<String>) -> Vec<String> {
    let (raw_tx, raw_rx) = mpsc::sync_channel::<String>(2);
    let (out_tx, out_rx) = mpsc::sync_channel::<String>(2);

    // Stage 1: producer. Blocks whenever the channel already holds 2 lines.
    thread::spawn(move || {
        for line in lines {
            raw_tx.send(line).unwrap();
        }
    }); // raw_tx dropped: stage 2's loop ends after the last line

    // Stage 2: transform. Owns the receiving end of stage 1 and the sending end of stage 3.
    thread::spawn(move || {
        for line in raw_rx {
            let trimmed = line.trim();
            if !trimmed.is_empty() {
                out_tx.send(trimmed.to_uppercase()).unwrap();
            }
        }
    }); // out_tx dropped: the collect below ends

    // Stage 3: the calling thread. Both Senders live in the spawned threads
    // only, so nothing on this side keeps the channel open.
    out_rx.into_iter().collect()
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

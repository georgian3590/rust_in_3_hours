//! # borrowing1 — Fix the borrow conflicts
//!
//! Reference solution.

/// 1. Return the first element if present, and push `extra` onto the Vec.
pub fn first_then_push(v: &mut Vec<i32>, extra: i32) -> Option<i32> {
    // Copy the `i32` out before mutating `v`; NLL ends the shared borrow here.
    let first = v.first().copied();
    v.push(extra);
    first
}

/// 2. Log `msg`, return the total number of messages so far, and also return
///    the previous last message length (0 if empty) — without cloning strings.
pub fn push_and_report(log: &mut Vec<String>, msg: &str) -> (usize, usize) {
    // Extract the `usize` length while `log` is shared-borrowed; then mutate.
    let prev_len = log.last().map_or(0, String::len);
    log.push(msg.to_string());
    (log.len(), prev_len)
}

/// 3. Append a greeting for every player into `self.log`.
pub struct Lobby {
    pub players: Vec<String>,
    pub log: Vec<String>,
}

impl Lobby {
    #[allow(dead_code)]
    fn log_mut(&mut self) -> &mut Vec<String> {
        &mut self.log
    }

    pub fn greet_all(&mut self) {
        // Borrow splitting: the compiler tracks `self.players` (shared) and
        // `self.log` (exclusive) independently when accessed directly.
        for p in &self.players {
            self.log.push(format!("hi {p}"));
        }
    }
}

/// 4. Remove all negative numbers from `v` in place.
pub fn drop_negatives(v: &mut Vec<i32>) {
    v.retain(|x| *x >= 0);
}

/// 5. Ensure `v` has at least one element (pushing 0 if empty), then bump
///    the last element by `delta` and return its new value.
pub fn bump_last(v: &mut Vec<i32>, delta: i32) -> i32 {
    if let Some(last) = v.last_mut() {
        *last += delta;
        *last
    } else {
        v.push(delta);
        delta
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_then_push_works() {
        let mut v = vec![10, 20];
        assert_eq!(first_then_push(&mut v, 30), Some(10));
        assert_eq!(v, vec![10, 20, 30]);

        let mut empty = vec![];
        assert_eq!(first_then_push(&mut empty, 5), None);
        assert_eq!(empty, vec![5]);
    }

    #[test]
    fn push_and_report_works() {
        let mut log = vec![];
        assert_eq!(push_and_report(&mut log, "hello"), (1, 0));
        assert_eq!(push_and_report(&mut log, "world!"), (2, 5));
        assert_eq!(log, vec!["hello", "world!"]);
    }

    #[test]
    fn lobby_greets_all() {
        let mut lobby = Lobby {
            players: vec!["Ada".into(), "Grace".into()],
            log: vec![],
        };
        lobby.greet_all();
        assert_eq!(lobby.log, vec!["hi Ada", "hi Grace"]);
    }

    #[test]
    fn drops_negatives_in_order() {
        let mut v = vec![-1, 2, -3, -4, 5, 0, -6];
        drop_negatives(&mut v);
        assert_eq!(v, vec![2, 5, 0]);
    }

    #[test]
    fn bumps_last() {
        let mut v = vec![1, 2, 3];
        assert_eq!(bump_last(&mut v, 10), 13);
        assert_eq!(v, vec![1, 2, 13]);

        let mut empty = vec![];
        assert_eq!(bump_last(&mut empty, 7), 7);
        assert_eq!(empty, vec![7]);
    }
}

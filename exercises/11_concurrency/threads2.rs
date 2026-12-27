//! # threads2 — Shared state: Arc<Mutex<HashMap>>
//!
//! Two parts.
//!
//! **Part 1: make it compile.** `total_len` was written by someone who only
//! ever wrote single-threaded Rust. It uses `Rc` and `RefCell`, which are not
//! thread-safe, so it does not compile: read the error messages
//! (first `Rc<RefCell<usize>> cannot be sent between threads safely`; fix that
//! and you'll get `RefCell<usize> cannot be shared between threads safely`).
//! Swap in the thread-safe equivalents and adjust the method calls. Keep the
//! overall shape: one thread per word.
//!
//! **Part 2: implement `count_words`.** Spawn one thread per text (with
//! `thread::spawn`, so every thread must own what it uses). All threads update a
//! single shared `Arc<Mutex<HashMap<String, usize>>>`. After joining, get the map
//! *out* of the `Arc<Mutex<..>>` without cloning it.
//!
//! Concepts: `Send`/`Sync`, `Arc::clone`, `Mutex::lock` and the RAII guard,
//! `Arc::try_unwrap`, `Mutex::into_inner`.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::thread;

/// Total number of bytes across all `words`, each word measured on its own thread.
///
/// e.g. total_len(vec!["ab".into(), "cde".into()]) == 5
pub fn total_len(words: Vec<String>) -> usize {
    let total = Rc::new(RefCell::new(0));
    let mut handles = Vec::new();
    for word in words {
        let total = Rc::clone(&total);
        handles.push(thread::spawn(move || {
            *total.borrow_mut() += word.len();
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    *total.borrow()
}

/// Normalise a raw token: strip leading/trailing characters that are not
/// alphanumeric, then lowercase. Returns `None` if nothing is left.
///
/// e.g. normalize("Hello,") == Some("hello"), normalize("--") == None,
/// normalize("don't") == Some("don't") (inner punctuation is kept).
pub fn normalize(token: &str) -> Option<String> {
    let trimmed = token.trim_matches(|c: char| !c.is_alphanumeric());
    if trimmed.is_empty() { None } else { Some(trimmed.to_lowercase()) }
}

/// Count normalised words across all `texts` (split on whitespace, then
/// `normalize`), one `thread::spawn` per text, all writing into one shared map.
///
/// e.g. count_words(vec!["The cat".into(), "the end.".into()]) gives
/// {"the": 2, "cat": 1, "end": 1}.
pub fn count_words(texts: Vec<String>) -> HashMap<String, usize> {
    let counts: Arc<Mutex<HashMap<String, usize>>> = Arc::new(Mutex::new(HashMap::new()));
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn total_len_sums_bytes_across_threads() {
        assert_eq!(total_len(s(&["ab", "cde"])), 5);
        assert_eq!(total_len(s(&["héllo"])), 6); // bytes, not chars
        assert_eq!(total_len(vec![]), 0);
        let many: Vec<String> = (0..64).map(|_| "xyz".to_string()).collect();
        assert_eq!(total_len(many), 192);
    }

    #[test]
    fn normalize_strips_outer_punctuation_and_lowercases() {
        assert_eq!(normalize("Hello,"), Some("hello".to_string()));
        assert_eq!(normalize("(Rust!)"), Some("rust".to_string()));
        assert_eq!(normalize("don't"), Some("don't".to_string()));
        assert_eq!(normalize("--"), None);
    }

    #[test]
    fn counts_words_across_texts() {
        let counts = count_words(s(&["the cat", "The dog!", "a cat, the end"]));
        let mut pairs: Vec<(&str, usize)> = counts.iter().map(|(k, v)| (k.as_str(), *v)).collect();
        pairs.sort();
        assert_eq!(
            pairs,
            vec![("a", 1), ("cat", 2), ("dog", 1), ("end", 1), ("the", 3)]
        );
    }

    #[test]
    fn empty_inputs_give_empty_map() {
        assert!(count_words(vec![]).is_empty());
        assert!(count_words(s(&["", "   ", "-- !!"])).is_empty());
    }

    #[test]
    fn many_threads_do_not_lose_updates() {
        let texts: Vec<String> = (0..100).map(|i| format!("alpha beta beta n{}", i % 4)).collect();
        let counts = count_words(texts);
        assert_eq!(counts["alpha"], 100);
        assert_eq!(counts["beta"], 200);
        for i in 0..4 {
            assert_eq!(counts[&format!("n{i}")], 25);
        }
        assert_eq!(counts.len(), 6);
    }
}

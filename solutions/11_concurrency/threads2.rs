//! # threads2 — Shared state: Arc<Mutex<HashMap>>
//!
//! Reference solution.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::thread;

pub fn total_len(words: Vec<String>) -> usize {
    // Rc -> Arc (atomic refcount, so it's Send + Sync)
    // RefCell -> Mutex (synchronised interior mutability, so it's Sync)
    // (For a lone counter, an AtomicUsize would be even better.)
    let total = Arc::new(Mutex::new(0));
    let mut handles = Vec::new();
    for word in words {
        let total = Arc::clone(&total);
        handles.push(thread::spawn(move || {
            *total.lock().unwrap() += word.len();
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    *total.lock().unwrap()
}

pub fn normalize(token: &str) -> Option<String> {
    let trimmed = token.trim_matches(|c: char| !c.is_alphanumeric());
    if trimmed.is_empty() { None } else { Some(trimmed.to_lowercase()) }
}

pub fn count_words(texts: Vec<String>) -> HashMap<String, usize> {
    let counts: Arc<Mutex<HashMap<String, usize>>> = Arc::new(Mutex::new(HashMap::new()));
    let handles: Vec<_> = texts
        .into_iter()
        .map(|text| {
            let counts = Arc::clone(&counts);
            thread::spawn(move || {
                // Do the parsing outside the lock, then hold it once for the
                // whole batch: short critical sections, few lock round-trips.
                let words: Vec<String> = text.split_whitespace().filter_map(normalize).collect();
                let mut map = counts.lock().unwrap();
                for w in words {
                    *map.entry(w).or_insert(0) += 1;
                }
            }) // `map` (the guard) is dropped here, unlocking the mutex
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    // All clones were dropped when the threads finished, so we hold the only
    // strong reference: unwrap the Arc, then take the map out of the Mutex.
    Arc::try_unwrap(counts)
        .expect("all worker threads have been joined")
        .into_inner()
        .unwrap()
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

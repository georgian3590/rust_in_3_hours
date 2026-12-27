//! # iterators1 — From loops to iterator chains
//!
//! Reference solution.

use std::collections::HashMap;
use std::num::ParseIntError;

pub fn sum_of_odd_squares(xs: &[i64]) -> i64 {
    xs.iter().filter(|&&x| x % 2 != 0).map(|x| x * x).sum()
}

pub fn acronym(phrase: &str) -> String {
    phrase
        .split_whitespace()
        .filter_map(|word| word.chars().next())
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

/// `zip` stops at the shorter input, and there is no indexing, so no bounds checks.
pub fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// Collecting into `Result<Vec<_>, _>` short-circuits on the first `Err`.
pub fn parse_all(inputs: &[&str]) -> Result<Vec<i32>, ParseIntError> {
    inputs.iter().map(|s| s.trim().parse::<i32>()).collect()
}

/// `windows(2)` yields `[]` for slices shorter than 2, and `max` of nothing is `None`.
pub fn largest_rise(xs: &[i32]) -> Option<i32> {
    xs.windows(2).map(|w| w[1] - w[0]).max()
}

/// An inclusive range `start..=end` is empty when `start > end`.
pub fn expand_ranges(ranges: &[(u32, u32)]) -> Vec<u32> {
    ranges.iter().flat_map(|&(start, end)| start..=end).collect()
}

pub fn split_by_sign(xs: &[i32]) -> (Vec<i32>, Vec<i32>) {
    xs.iter().copied().partition(|&x| x >= 0)
}

pub fn word_frequencies(text: &str) -> HashMap<String, usize> {
    text.split_whitespace().fold(HashMap::new(), |mut freq, word| {
        *freq.entry(word.to_lowercase()).or_insert(0) += 1;
        freq
    })
}

/// `max_by_key` returns the LAST maximum on ties, so it fails the tie test.
/// `reduce` with a strict `>` keeps the first one. (`.rev().max_by_key(..)` also works.)
pub fn longest_word(text: &str) -> Option<&str> {
    text.split_whitespace()
        .reduce(|best, word| if word.len() > best.len() { word } else { best })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn odd_squares() {
        assert_eq!(sum_of_odd_squares(&[1, 2, 3, 4, 5]), 35);
        assert_eq!(sum_of_odd_squares(&[-3, 2]), 9);
        assert_eq!(sum_of_odd_squares(&[2, 4]), 0);
        assert_eq!(sum_of_odd_squares(&[]), 0);
    }

    #[test]
    fn acronyms() {
        assert_eq!(acronym("Portable network graphics"), "PNG");
        assert_eq!(acronym("  as   soon as possible "), "ASAP");
        assert_eq!(acronym(""), "");
    }

    #[test]
    fn dot_products() {
        assert_eq!(dot(&[1.0, 2.0, 3.0], &[4.0, 5.0, 6.0]), 32.0);
        assert_eq!(dot(&[1.0, 2.0, 3.0], &[2.0]), 2.0);
        assert_eq!(dot(&[], &[1.0]), 0.0);
    }

    #[test]
    fn parse_all_or_first_error() {
        assert_eq!(parse_all(&["1", " -2", "30 "]), Ok(vec![1, -2, 30]));
        assert_eq!(parse_all(&[]), Ok(vec![]));
        let err = parse_all(&["1", "x", ""]).unwrap_err();
        assert_eq!(err, "x".parse::<i32>().unwrap_err());
    }

    #[test]
    fn rises() {
        assert_eq!(largest_rise(&[1, 5, 2, 10]), Some(8));
        assert_eq!(largest_rise(&[9, 7, 4]), Some(-2));
        assert_eq!(largest_rise(&[3, 3]), Some(0));
        assert_eq!(largest_rise(&[42]), None);
        assert_eq!(largest_rise(&[]), None);
    }

    #[test]
    fn ranges_expand() {
        assert_eq!(expand_ranges(&[(1, 3), (7, 8)]), vec![1, 2, 3, 7, 8]);
        assert_eq!(expand_ranges(&[(5, 5), (9, 2), (0, 1)]), vec![5, 0, 1]);
        assert_eq!(expand_ranges(&[]), Vec::<u32>::new());
    }

    #[test]
    fn sign_split() {
        assert_eq!(split_by_sign(&[3, -1, 0, -7, 2]), (vec![3, 0, 2], vec![-1, -7]));
        assert_eq!(split_by_sign(&[]), (vec![], vec![]));
    }

    #[test]
    fn frequencies() {
        let f = word_frequencies("The cat and THE hat and the bat");
        assert_eq!(f.len(), 5);
        assert_eq!(f["the"], 3);
        assert_eq!(f["and"], 2);
        assert_eq!(f["cat"], 1);
        assert!(word_frequencies("   ").is_empty());
    }

    #[test]
    fn longest_word_prefers_first_on_ties() {
        assert_eq!(longest_word("one three seven"), Some("three"));
        assert_eq!(longest_word("ab cd ef"), Some("ab"));
        assert_eq!(longest_word("a bb cc d"), Some("bb"));
        assert_eq!(longest_word("   "), None);
    }

    #[test]
    fn no_loops_in_implementation() {
        // `include_str!` resolves relative to this file, so this reads the file itself.
        let src = include_str!("iterators1.rs");
        let code = src.split("#[cfg(test)]").next().unwrap();
        for (n, line) in code.lines().enumerate() {
            let line = line.split("//").next().unwrap();
            let has_loop = line
                .split(|c: char| !c.is_alphanumeric() && c != '_')
                .any(|word| matches!(word, "for" | "while" | "loop"));
            assert!(!has_loop, "line {}: rewrite as an iterator chain: `{}`", n + 1, line.trim());
        }
    }
}

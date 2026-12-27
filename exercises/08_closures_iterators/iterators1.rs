//! # iterators1 — From loops to iterator chains
//!
//! Every function below already works. Each one is written imperatively, with
//! `for` loops, mutable accumulators and manual indexing. Your job is to refactor
//! each body into a **single iterator chain** (one expression, no `let mut`).
//!
//! The behaviour tests already pass and must keep passing. They are your safety net.
//! The exercise is solved when the `no_loops_in_implementation` test passes too:
//! it scans this file and rejects the keywords `for`, `while` and `loop` anywhere
//! above the test module (comments are ignored).
//!
//! Useful tools: `filter`, `map`, `filter_map`, `flat_map`, `zip`, `sum`, `max`,
//! `fold`, `reduce`, `partition`, `windows`, `copied`, and `collect` into
//! `String`, `Vec`, `HashMap` or `Result<Vec<_>, _>`.
//!
//! Watch out for `longest_word`: one obvious adapter returns the wrong element on ties.

use std::collections::HashMap;
use std::num::ParseIntError;

/// Sum of the squares of the odd numbers.
///
/// ```
/// assert_eq!(sum_of_odd_squares(&[1, 2, 3]), 10); // 1 + 9
/// ```
pub fn sum_of_odd_squares(xs: &[i64]) -> i64 {
    let mut total = 0;
    for &x in xs {
        if x % 2 != 0 {
            total += x * x;
        }
    }
    total
}

/// Upper-cased first letters of each whitespace-separated word.
///
/// ```
/// assert_eq!(acronym("Portable network graphics"), "PNG");
/// ```
pub fn acronym(phrase: &str) -> String {
    let mut out = String::new();
    for word in phrase.split_whitespace() {
        if let Some(c) = word.chars().next() {
            out.push(c.to_ascii_uppercase());
        }
    }
    out
}

/// Dot product. If the slices differ in length, the extra elements are ignored.
///
/// ```
/// assert_eq!(dot(&[1.0, 2.0], &[3.0, 4.0]), 11.0);
/// ```
pub fn dot(a: &[f64], b: &[f64]) -> f64 {
    let mut total = 0.0;
    for i in 0..a.len().min(b.len()) {
        total += a[i] * b[i];
    }
    total
}

/// Parses every string (surrounding whitespace allowed) or returns the first error.
///
/// ```
/// assert_eq!(parse_all(&["1", " 2 "]), Ok(vec![1, 2]));
/// assert!(parse_all(&["1", "two"]).is_err());
/// ```
pub fn parse_all(inputs: &[&str]) -> Result<Vec<i32>, ParseIntError> {
    let mut out = Vec::new();
    for s in inputs {
        out.push(s.trim().parse::<i32>()?);
    }
    Ok(out)
}

/// The largest difference `xs[i] - xs[i - 1]` between neighbours
/// (possibly negative), or `None` with fewer than two elements.
///
/// ```
/// assert_eq!(largest_rise(&[1, 5, 2, 10]), Some(8));
/// ```
pub fn largest_rise(xs: &[i32]) -> Option<i32> {
    let mut best: Option<i32> = None;
    for i in 1..xs.len() {
        let rise = xs[i] - xs[i - 1];
        if best.is_none_or(|b| rise > b) {
            best = Some(rise);
        }
    }
    best
}

/// Expands inclusive ranges `(start, end)` into one list. Empty ranges
/// (`start > end`) contribute nothing.
///
/// ```
/// assert_eq!(expand_ranges(&[(1, 3), (7, 8)]), vec![1, 2, 3, 7, 8]);
/// ```
pub fn expand_ranges(ranges: &[(u32, u32)]) -> Vec<u32> {
    let mut out = Vec::new();
    for &(start, end) in ranges {
        let mut n = start;
        while n <= end {
            out.push(n);
            n += 1;
        }
    }
    out
}

/// Splits numbers into (non-negative, negative), preserving order.
///
/// ```
/// assert_eq!(split_by_sign(&[3, -1, 0, -7]), (vec![3, 0], vec![-1, -7]));
/// ```
pub fn split_by_sign(xs: &[i32]) -> (Vec<i32>, Vec<i32>) {
    let mut non_negative = Vec::new();
    let mut negative = Vec::new();
    for &x in xs {
        if x >= 0 {
            non_negative.push(x);
        } else {
            negative.push(x);
        }
    }
    (non_negative, negative)
}

/// Counts words case-insensitively (words are separated by whitespace).
///
/// ```
/// let f = word_frequencies("a B b");
/// assert_eq!(f["b"], 2);
/// ```
pub fn word_frequencies(text: &str) -> HashMap<String, usize> {
    let mut freq = HashMap::new();
    for word in text.split_whitespace() {
        *freq.entry(word.to_lowercase()).or_insert(0) += 1;
    }
    freq
}

/// The longest word (by byte length). On ties, the FIRST longest word wins.
///
/// ```
/// assert_eq!(longest_word("one three seven"), Some("three"));
/// ```
pub fn longest_word(text: &str) -> Option<&str> {
    let mut best: Option<&str> = None;
    for word in text.split_whitespace() {
        match best {
            Some(b) if b.len() >= word.len() => {}
            _ => best = Some(word),
        }
    }
    best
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

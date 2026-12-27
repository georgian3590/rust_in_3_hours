//! # iterators2 — Build your own iterators ★
//!
//! Implement `Iterator` (and friends) for three types. Once `next` exists, every
//! adapter in std works on your type for free, and the tests use plenty of them.
//!
//! **Part 1: `Fib`.** Yields the Fibonacci numbers 0, 1, 1, 2, 3, 5, ... as `u64`.
//! Instead of overflowing, the iterator simply **ends** after the largest Fibonacci
//! number that fits in a `u64` (and keeps returning `None` afterwards).
//! You design the fields. Tip: `u64::checked_add` returns `None` on overflow.
//!
//! **Part 2: `RunLength<I>`.** A generic *adapter*: it wraps any iterator and groups
//! consecutive equal items into `(item, count)` pairs. It must be lazy (it works on
//! infinite inputs). The extension trait `RunLengthExt` is already written, so every
//! iterator gets a `.run_length()` method. Then use it to write `rle_encode`.
//!
//! **Part 3: `Span`.** A half-open range of `u32` (`start..end`) that can be consumed
//! from both ends. Implement `next`, `size_hint` and `next_back`. `ExactSizeIterator`
//! is already implemented: its provided `len()` trusts your `size_hint`, so make it exact.
//! Careful near `u32::MAX`: nothing may overflow.

use std::iter::Peekable;

// ---------------------------------------------------------------- Part 1

/// Fibonacci numbers that fit in a `u64`.
///
/// ```
/// let first: Vec<u64> = Fib::new().take(6).collect();
/// assert_eq!(first, [0, 1, 1, 2, 3, 5]);
/// ```
pub struct Fib {
    // TODO: your fields here
}

impl Fib {
    /// A fresh sequence starting at 0.
    pub fn new() -> Self {
        todo!()
    }
}

impl Iterator for Fib {
    type Item = u64;

    fn next(&mut self) -> Option<u64> {
        todo!()
    }
}

// ---------------------------------------------------------------- Part 2

/// Groups consecutive equal items: `a a b a` becomes `(a, 2) (b, 1) (a, 1)`.
///
/// ```
/// let runs: Vec<(char, usize)> = "aab".chars().run_length().collect();
/// assert_eq!(runs, [('a', 2), ('b', 1)]);
/// ```
pub struct RunLength<I: Iterator> {
    inner: Peekable<I>,
}

impl<I: Iterator> RunLength<I> {
    /// Wraps `iter`. (Hint: `Iterator::peekable`.)
    pub fn new(iter: I) -> Self {
        todo!()
    }
}

impl<I> Iterator for RunLength<I>
where
    I: Iterator,
    I::Item: PartialEq,
{
    type Item = (I::Item, usize);

    fn next(&mut self) -> Option<Self::Item> {
        todo!()
    }
}

/// Extension trait: adds `.run_length()` to every iterator. (Already done.)
pub trait RunLengthExt: Iterator + Sized {
    fn run_length(self) -> RunLength<Self> {
        RunLength::new(self)
    }
}

impl<I: Iterator> RunLengthExt for I {}

/// Classic run-length encoding: each run becomes `<count><char>`, and the count
/// is omitted when it is 1. Use `run_length` and a single iterator chain.
///
/// ```
/// assert_eq!(rle_encode("WWWWBWW"), "4WB2W");
/// ```
pub fn rle_encode(s: &str) -> String {
    todo!()
}

// ---------------------------------------------------------------- Part 3

/// The numbers `start..end`. If `start >= end` the span is empty.
///
/// ```
/// let v: Vec<u32> = Span::new(2, 5).rev().collect();
/// assert_eq!(v, [4, 3, 2]);
/// ```
pub struct Span {
    start: u32,
    end: u32,
}

impl Span {
    pub fn new(start: u32, end: u32) -> Self {
        Span { start, end }
    }
}

impl Iterator for Span {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        todo!()
    }

    /// Must return `(n, Some(n))` where `n` is the number of items left.
    fn size_hint(&self) -> (usize, Option<usize>) {
        todo!()
    }
}

impl DoubleEndedIterator for Span {
    fn next_back(&mut self) -> Option<u32> {
        todo!()
    }
}

impl ExactSizeIterator for Span {}

#[cfg(test)]
mod tests {
    use super::*;

    // ---- Fib

    #[test]
    fn fib_starts_correctly() {
        let first: Vec<u64> = Fib::new().take(10).collect();
        assert_eq!(first, [0, 1, 1, 2, 3, 5, 8, 13, 21, 34]);
    }

    #[test]
    fn fib_ends_before_overflow() {
        assert_eq!(Fib::new().count(), 94);
        assert_eq!(Fib::new().last(), Some(12_200_160_415_121_876_738));
    }

    #[test]
    fn fib_stays_exhausted() {
        let mut fib = Fib::new();
        for _ in 0..94 {
            assert!(fib.next().is_some());
        }
        assert_eq!(fib.next(), None);
        assert_eq!(fib.next(), None);
    }

    #[test]
    fn fib_works_with_adapters() {
        let even_sum: u64 = Fib::new()
            .take_while(|&f| f <= 4_000_000)
            .filter(|f| f % 2 == 0)
            .sum();
        assert_eq!(even_sum, 4_613_732);
        assert_eq!(Fib::new().position(|f| f > 1000), Some(17));
    }

    // ---- RunLength

    #[test]
    fn run_length_groups_chars() {
        let runs: Vec<(char, usize)> = "aaabccdddd".chars().run_length().collect();
        assert_eq!(runs, [('a', 3), ('b', 1), ('c', 2), ('d', 4)]);
    }

    #[test]
    fn run_length_of_nothing_is_nothing() {
        assert_eq!("".chars().run_length().next(), None);
    }

    #[test]
    fn run_length_only_merges_adjacent_items() {
        let runs: Vec<(i32, usize)> = vec![1, 1, 2, 1, 1, 1].into_iter().run_length().collect();
        assert_eq!(runs, [(1, 2), (2, 1), (1, 3)]);
    }

    #[test]
    fn run_length_works_with_owned_items() {
        let words = vec![String::from("hi"), String::from("hi"), String::from("yo")];
        let runs: Vec<(String, usize)> = words.into_iter().run_length().collect();
        assert_eq!(runs, [(String::from("hi"), 2), (String::from("yo"), 1)]);
    }

    #[test]
    fn run_length_is_lazy() {
        let infinite = std::iter::repeat_n(7, 5).chain(std::iter::repeat(8));
        let mut runs = infinite.run_length();
        assert_eq!(runs.next(), Some((7, 5)));
    }

    #[test]
    fn run_length_composes_with_fib() {
        let runs: Vec<(u64, usize)> = Fib::new().take(5).run_length().collect();
        assert_eq!(runs, [(0, 1), (1, 2), (2, 1), (3, 1)]);
    }

    #[test]
    fn rle_encoding() {
        assert_eq!(rle_encode("WWWWBWW"), "4WB2W");
        assert_eq!(rle_encode("abc"), "abc");
        assert_eq!(rle_encode(""), "");
        assert_eq!(rle_encode("héééllo"), "h3é2lo");
        assert_eq!(rle_encode(&"z".repeat(12)), "12z");
    }

    // ---- Span

    #[test]
    fn span_forwards_and_backwards() {
        assert_eq!(Span::new(2, 5).collect::<Vec<_>>(), [2, 3, 4]);
        assert_eq!(Span::new(2, 5).rev().collect::<Vec<_>>(), [4, 3, 2]);
    }

    #[test]
    fn span_ends_meet_in_the_middle() {
        let mut s = Span::new(1, 5);
        assert_eq!(s.next(), Some(1));
        assert_eq!(s.next_back(), Some(4));
        assert_eq!(s.len(), 2);
        assert_eq!(s.next_back(), Some(3));
        assert_eq!(s.next(), Some(2));
        assert_eq!(s.next(), None);
        assert_eq!(s.next_back(), None);
        assert_eq!(s.len(), 0);
    }

    #[test]
    fn span_empty_when_start_not_below_end() {
        assert_eq!(Span::new(5, 5).count(), 0);
        let mut backwards = Span::new(5, 2);
        assert_eq!(backwards.len(), 0);
        assert_eq!(backwards.next(), None);
        assert_eq!(backwards.next_back(), None);
    }

    #[test]
    fn span_size_hint_is_exact() {
        let mut s = Span::new(10, 13);
        assert_eq!(s.size_hint(), (3, Some(3)));
        s.next();
        assert_eq!(s.size_hint(), (2, Some(2)));
        assert_eq!(Span::new(0, u32::MAX).len(), u32::MAX as usize);
    }

    #[test]
    fn span_near_u32_max_does_not_overflow() {
        let top: Vec<u32> = Span::new(u32::MAX - 2, u32::MAX).collect();
        assert_eq!(top, [u32::MAX - 2, u32::MAX - 1]);
        let top_rev: Vec<u32> = Span::new(u32::MAX - 2, u32::MAX).rev().collect();
        assert_eq!(top_rev, [u32::MAX - 1, u32::MAX - 2]);
        let mut bottom = Span::new(0, 2);
        assert_eq!(bottom.next_back(), Some(1));
        assert_eq!(bottom.next_back(), Some(0));
        assert_eq!(bottom.next_back(), None);
    }

    #[test]
    fn span_unlocks_double_ended_adapters() {
        assert_eq!(Span::new(0, 10).rev().step_by(3).collect::<Vec<_>>(), [9, 6, 3, 0]);
        assert_eq!(Span::new(1, 6).rposition(|x| x % 2 == 0), Some(3));
        let pairs: Vec<(u32, u32)> = Span::new(0, 3).zip(Span::new(0, 3).rev()).collect();
        assert_eq!(pairs, [(0, 2), (1, 1), (2, 0)]);
        assert_eq!(Span::new(0, 100).rfind(|x| x % 7 == 0), Some(98));
    }
}

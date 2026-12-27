//! # iterators2 — Build your own iterators ★
//!
//! Reference solution.

use std::iter::Peekable;

// ---------------------------------------------------------------- Part 1

/// `curr` is the next value to yield. `next` becomes `None` once computing it
/// would overflow, and one step later `curr` becomes `None` too, which ends the
/// sequence without ever losing the last representable number.
pub struct Fib {
    curr: Option<u64>,
    next: Option<u64>,
}

impl Fib {
    pub fn new() -> Self {
        Fib { curr: Some(0), next: Some(1) }
    }
}

impl Default for Fib {
    fn default() -> Self {
        Self::new()
    }
}

impl Iterator for Fib {
    type Item = u64;

    fn next(&mut self) -> Option<u64> {
        let out = self.curr?;
        self.curr = self.next;
        self.next = self.next.and_then(|n| n.checked_add(out));
        Some(out)
    }
}

// ---------------------------------------------------------------- Part 2

pub struct RunLength<I: Iterator> {
    inner: Peekable<I>,
}

impl<I: Iterator> RunLength<I> {
    pub fn new(iter: I) -> Self {
        RunLength { inner: iter.peekable() }
    }
}

impl<I> Iterator for RunLength<I>
where
    I: Iterator,
    I::Item: PartialEq,
{
    type Item = (I::Item, usize);

    fn next(&mut self) -> Option<Self::Item> {
        let item = self.inner.next()?;
        let mut count = 1;
        // `next_if_eq` consumes the next item only if it equals `item`.
        while self.inner.next_if_eq(&item).is_some() {
            count += 1;
        }
        Some((item, count))
    }
}

pub trait RunLengthExt: Iterator + Sized {
    fn run_length(self) -> RunLength<Self> {
        RunLength::new(self)
    }
}

impl<I: Iterator> RunLengthExt for I {}

pub fn rle_encode(s: &str) -> String {
    s.chars()
        .run_length()
        .map(|(c, n)| if n == 1 { c.to_string() } else { format!("{n}{c}") })
        .collect()
}

// ---------------------------------------------------------------- Part 3

/// Invariant: the remaining items are exactly `start..end` (empty if `start >= end`).
/// `next` increments `start` only while `start < end`, and `next_back` decrements
/// `end` only while `end > start`, so neither can overflow.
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
        if self.start < self.end {
            self.start += 1;
            Some(self.start - 1)
        } else {
            None
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = self.end.saturating_sub(self.start) as usize;
        (n, Some(n))
    }
}

impl DoubleEndedIterator for Span {
    fn next_back(&mut self) -> Option<u32> {
        if self.start < self.end {
            self.end -= 1;
            Some(self.end)
        } else {
            None
        }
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

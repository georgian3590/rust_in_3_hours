//! # typestate1 — Type-state builders & const generics ★
//!
//! Part 1: Build a `Request<State>` builder using zero-sized markers `NoUrl`
//! and `HasUrl` plus `PhantomData<State>`.
//! - `Request::new()` creates `Request<NoUrl>` with method `"GET"`.
//! - `.method(...)` works in ANY state.
//! - `.url(...)` transitions `Request<NoUrl>` -> `Request<HasUrl>`.
//! - `.send()` exists ONLY on `Request<HasUrl>`! Calling `.send()` on a
//!   `Request<NoUrl>` is a compile error (even though this runner only tests
//!   passing cases, try uncommenting a call without `.url()` to see it fail!).
//!
//! Part 2: Build a fixed-capacity ring buffer `RingBuf<T, const N: usize>`
//! backed by `[Option<T>; N]` (Wait: to keep `T` generic without `Copy`,
//! initialize with `std::array::from_fn(|_| None)`!).

use std::marker::PhantomData;

pub struct NoUrl;
pub struct HasUrl;

pub struct Request<State> {
    url: Option<String>,
    method: String,
    _state: PhantomData<State>,
}

impl Request<NoUrl> {
    pub fn new() -> Self {
        todo!()
    }

    /// Transition from `NoUrl` to `HasUrl`.
    pub fn url(self, url: &str) -> Request<HasUrl> {
        todo!()
    }
}

impl<State> Request<State> {
    /// Available in any state.
    pub fn method(mut self, method: &str) -> Self {
        todo!()
    }
}

impl Request<HasUrl> {
    /// Format the finalized request as `"<METHOD> <URL>"`.
    /// Only exists on `Request<HasUrl>`!
    pub fn send(self) -> String {
        todo!()
    }
}

pub struct RingBuf<T, const N: usize> {
    buf: [Option<T>; N],
    head: usize,
    len: usize,
}

impl<T, const N: usize> RingBuf<T, N> {
    pub fn new() -> Self {
        Self {
            buf: std::array::from_fn(|_| None),
            head: 0,
            len: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Push `val`. If already full (`len == N`), return `Err(val)`.
    /// (If `N == 0`, always return `Err(val)`.)
    pub fn push(&mut self, val: T) -> Result<(), T> {
        todo!()
    }

    /// Pop the oldest value (FIFO), or `None` if empty.
    pub fn pop(&mut self) -> Option<T> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typestate_request_builder() {
        let out = Request::new().url("https://example.com").send();
        assert_eq!(out, "GET https://example.com");

        let post = Request::new()
            .method("POST")
            .url("https://example.com/api")
            .send();
        assert_eq!(post, "POST https://example.com/api");

        // Zero-sized state markers add zero bytes:
        assert_eq!(
            std::mem::size_of::<Request<NoUrl>>(),
            std::mem::size_of::<Request<HasUrl>>()
        );
    }

    #[test]
    fn ring_buffer_fifo_and_wraparound() {
        let mut rb: RingBuf<i32, 3> = RingBuf::new();
        assert!(rb.is_empty());
        assert_eq!(rb.push(1), Ok(()));
        assert_eq!(rb.push(2), Ok(()));
        assert_eq!(rb.push(3), Ok(()));
        assert_eq!(rb.push(4), Err(4));

        assert_eq!(rb.pop(), Some(1));
        assert_eq!(rb.push(4), Ok(()));
        assert_eq!(rb.pop(), Some(2));
        assert_eq!(rb.pop(), Some(3));
        assert_eq!(rb.pop(), Some(4));
        assert_eq!(rb.pop(), None);
        assert!(rb.is_empty());
    }

    #[test]
    fn ring_buffer_zero_capacity_and_non_copy() {
        let mut zero: RingBuf<String, 0> = RingBuf::new();
        assert_eq!(zero.push("x".into()), Err("x".into()));
        assert_eq!(zero.pop(), None);

        let mut strings: RingBuf<String, 2> = RingBuf::new();
        strings.push("a".into()).unwrap();
        strings.push("b".into()).unwrap();
        assert_eq!(strings.pop().as_deref(), Some("a"));
    }
}

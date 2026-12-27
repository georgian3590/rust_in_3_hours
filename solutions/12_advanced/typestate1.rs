//! # typestate1 — Type-state builders & const generics ★
//!
//! Reference solution.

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
        Self {
            url: None,
            method: "GET".to_string(),
            _state: PhantomData,
        }
    }

    pub fn url(self, url: &str) -> Request<HasUrl> {
        Request {
            url: Some(url.to_string()),
            method: self.method,
            _state: PhantomData,
        }
    }
}

impl<State> Request<State> {
    pub fn method(mut self, method: &str) -> Self {
        self.method = method.to_string();
        self
    }
}

impl Request<HasUrl> {
    pub fn send(self) -> String {
        let url = self.url.expect("HasUrl invariant guarantees url is Some");
        format!("{} {url}", self.method)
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

    pub fn push(&mut self, val: T) -> Result<(), T> {
        if self.len == N {
            return Err(val);
        }
        let tail = (self.head + self.len) % N;
        self.buf[tail] = Some(val);
        self.len += 1;
        Ok(())
    }

    pub fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        let val = self.buf[self.head].take();
        self.head = (self.head + 1) % N;
        self.len -= 1;
        val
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

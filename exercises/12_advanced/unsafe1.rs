//! # unsafe1 — Safe abstraction over `MaybeUninit<T>` ★
//!
//! Implement a fixed-capacity stack `ArrayStack<T, const N: usize>` backed by
//! `[MaybeUninit<T>; N]` — no `Option<T>` tag overhead and no `T: Default`
//! requirement!
//!
//! Invariant:
//! - Slots `0..self.len` are ALWAYS initialized valid `T` values.
//! - Slots `self.len..N` are uninitialized and MUST NEVER be read or dropped.
//!
//! Write a clear `// SAFETY:` comment above every `unsafe` block!
//! Don't forget `Drop`: when `ArrayStack` is dropped, every initialized element
//! in `0..self.len` must be dropped via `assume_init_drop()` so non-`Copy`
//! values don't leak (there is a test that counts drops!).

use std::mem::MaybeUninit;

pub struct ArrayStack<T, const N: usize> {
    buf: [MaybeUninit<T>; N],
    len: usize,
}

impl<T, const N: usize> ArrayStack<T, N> {
    pub fn new() -> Self {
        Self {
            buf: [const { MaybeUninit::uninit() }; N],
            len: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Push `val` onto the stack. Returns `Err(val)` if already full.
    pub fn push(&mut self, val: T) -> Result<(), T> {
        todo!()
    }

    /// Pop the top element, or `None` if empty.
    pub fn pop(&mut self) -> Option<T> {
        todo!()
    }

    /// Borrow the top element without removing it.
    pub fn peek(&self) -> Option<&T> {
        todo!()
    }
}

impl<T, const N: usize> Drop for ArrayStack<T, N> {
    fn drop(&mut self) {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn push_pop_peek_and_capacity() {
        let mut s: ArrayStack<i32, 3> = ArrayStack::new();
        assert!(s.is_empty());
        assert_eq!(s.peek(), None);

        assert_eq!(s.push(10), Ok(()));
        assert_eq!(s.push(20), Ok(()));
        assert_eq!(s.push(30), Ok(()));
        assert_eq!(s.push(40), Err(40));
        assert_eq!(s.len(), 3);
        assert_eq!(s.peek(), Some(&30));

        assert_eq!(s.pop(), Some(30));
        assert_eq!(s.pop(), Some(20));
        assert_eq!(s.pop(), Some(10));
        assert_eq!(s.pop(), None);
        assert!(s.is_empty());
    }

    #[test]
    fn drops_only_initialized_elements() {
        #[derive(Debug)]
        struct DropCount<'a>(&'a Cell<usize>);
        impl Drop for DropCount<'_> {
            fn drop(&mut self) {
                self.0.set(self.0.get() + 1);
            }
        }

        let drops = Cell::new(0);
        {
            let mut s: ArrayStack<DropCount<'_>, 5> = ArrayStack::new();
            s.push(DropCount(&drops)).unwrap();
            s.push(DropCount(&drops)).unwrap();
            s.push(DropCount(&drops)).unwrap();
            let popped = s.pop().unwrap();
            drop(popped);
            assert_eq!(drops.get(), 1);
            // 2 elements remain initialized inside `s`; 3 slots are uninit.
        }
        assert_eq!(drops.get(), 3, "every pushed element must be dropped exactly once");
    }

    #[test]
    fn zero_capacity_stack() {
        let mut s: ArrayStack<String, 0> = ArrayStack::new();
        assert_eq!(s.push("nope".into()), Err("nope".into()));
        assert_eq!(s.pop(), None);
        assert_eq!(s.peek(), None);
    }
}

//! # unsafe1 — Safe abstraction over `MaybeUninit<T>` ★
//!
//! Reference solution.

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

    pub fn push(&mut self, val: T) -> Result<(), T> {
        if self.len == N {
            return Err(val);
        }
        self.buf[self.len].write(val);
        self.len += 1;
        Ok(())
    }

    pub fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        self.len -= 1;
        // SAFETY: `self.len` was > 0 before decrementing, so slot `self.len`
        // holds an initialized `T`. Decrementing `self.len` ensures we never
        // read or drop this slot a second time.
        Some(unsafe { self.buf[self.len].assume_init_read() })
    }

    pub fn peek(&self) -> Option<&T> {
        if self.len == 0 {
            return None;
        }
        // SAFETY: `self.len > 0`, so slot `self.len - 1` is initialized, and
        // the returned reference borrows `self` immutably so it cannot be popped.
        Some(unsafe { self.buf[self.len - 1].assume_init_ref() })
    }
}

impl<T, const N: usize> Drop for ArrayStack<T, N> {
    fn drop(&mut self) {
        for slot in &mut self.buf[..self.len] {
            // SAFETY: By our invariant, every slot in `0..self.len` is initialized,
            // and `drop` runs exactly once as the stack is destroyed.
            unsafe { slot.assume_init_drop() };
        }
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

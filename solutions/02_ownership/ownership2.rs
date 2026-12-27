//! # ownership2 — Moving values in, out, and through `&mut`
//!
//! Reference solution.

use std::mem;

// Taking `mut s: String` by value: we own it, so we may mutate it and give it back.
pub fn exclaim(mut s: String) -> String {
    s.push('!');
    s
}

pub fn pick_longer(a: String, b: String) -> String {
    // Whichever isn't returned is dropped (freed) at the end of the function.
    if b.len() > a.len() { b } else { a }
}

#[derive(Debug)]
pub struct Buffer {
    label: String,
    pending: String,
}

impl Buffer {
    pub fn new(label: &str) -> Buffer {
        Buffer { label: label.to_string(), pending: String::new() }
    }

    pub fn write(&mut self, text: &str) {
        self.pending.push_str(text);
    }

    pub fn peek(&self) -> &str {
        &self.pending
    }

    pub fn label(&self) -> &str {
        &self.label
    }

    pub fn flush(&mut self) -> String {
        // Leaves `String::new()` behind, which doesn't allocate.
        mem::take(&mut self.pending)
    }

    pub fn relabel(&mut self, new_label: String) -> String {
        mem::replace(&mut self.label, new_label)
    }

    pub fn swap_contents(&mut self, other: &mut Buffer) {
        // Swaps the two 24-byte headers; no heap data moves.
        mem::swap(&mut self.pending, &mut other.pending);
    }

    pub fn into_parts(self) -> (String, String) {
        // We own `self`, so we can destructure it and move the fields out.
        let Buffer { label, pending } = self;
        (label, pending)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exclaim_appends_in_place() {
        assert_eq!(exclaim(String::from("hi")), "hi!");
        assert_eq!(exclaim(String::new()), "!");
        let mut s = String::with_capacity(16);
        s.push_str("wow");
        let ptr = s.as_ptr();
        let out = exclaim(s);
        assert_eq!(out, "wow!");
        assert_eq!(out.as_ptr(), ptr, "should reuse the caller's buffer");
    }

    #[test]
    fn pick_longer_returns_the_original_string() {
        assert_eq!(pick_longer("abc".into(), "de".into()), "abc");
        assert_eq!(pick_longer("de".into(), "abc".into()), "abc");
        assert_eq!(pick_longer("tie".into(), "TIE".into()), "tie");
        assert_eq!(pick_longer("é".into(), "ab".into()), "é", "lengths are in bytes");
        let long = String::from("longest");
        let ptr = long.as_ptr();
        let winner = pick_longer("x".into(), long);
        assert_eq!(winner.as_ptr(), ptr);
    }

    #[test]
    fn flush_returns_contents_and_empties() {
        let mut b = Buffer::new("log");
        b.write("a");
        b.write("b");
        assert_eq!(b.flush(), "ab");
        assert_eq!(b.peek(), "");
        assert_eq!(b.flush(), "");
        b.write("c");
        assert_eq!(b.flush(), "c");
        assert_eq!(b.label(), "log");
    }

    #[test]
    fn flush_moves_the_buffer_instead_of_copying() {
        let mut b = Buffer::new("log");
        b.write("some pending text");
        let ptr = b.peek().as_ptr();
        let flushed = b.flush();
        assert_eq!(flushed.as_ptr(), ptr);
    }

    #[test]
    fn relabel_returns_old_label() {
        let mut b = Buffer::new("old");
        let old_ptr = b.label().as_ptr();
        let new_label = String::from("new");
        let new_ptr = new_label.as_ptr();
        let old = b.relabel(new_label);
        assert_eq!(old, "old");
        assert_eq!(old.as_ptr(), old_ptr);
        assert_eq!(b.label(), "new");
        assert_eq!(b.label().as_ptr(), new_ptr);
        assert_eq!(b.relabel("newer".into()), "new");
    }

    #[test]
    fn swap_contents_exchanges_pending_only() {
        let mut a = Buffer::new("a");
        let mut b = Buffer::new("b");
        a.write("from a");
        b.write("from b");
        a.swap_contents(&mut b);
        assert_eq!((a.label(), a.peek()), ("a", "from b"));
        assert_eq!((b.label(), b.peek()), ("b", "from a"));
        let mut empty = Buffer::new("e");
        a.swap_contents(&mut empty);
        assert_eq!(a.peek(), "");
        assert_eq!(empty.peek(), "from b");
    }

    #[test]
    fn into_parts_moves_both_fields_out() {
        let mut b = Buffer::new("final");
        b.write("data");
        let label_ptr = b.label().as_ptr();
        let pending_ptr = b.peek().as_ptr();
        let (label, pending) = b.into_parts();
        assert_eq!((label.as_str(), pending.as_str()), ("final", "data"));
        assert_eq!(label.as_ptr(), label_ptr);
        assert_eq!(pending.as_ptr(), pending_ptr);
    }
}

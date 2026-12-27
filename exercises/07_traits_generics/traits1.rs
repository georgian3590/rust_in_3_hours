//! # traits1 — Traits and default methods
//!
//! Define a `Measurable` trait with:
//! - required method `fn len_bytes(&self) -> usize;`
//! - default method `fn is_empty(&self) -> bool` built on `len_bytes`
//! - default method `fn describe(&self) -> String` returning `"empty"` when
//!   empty, or `"<n> bytes"` otherwise (e.g. `"5 bytes"`).
//!
//! Implement `Measurable` for `&str`, `String`, and `Vec<u8>`.
//! Also override `describe` for `Vec<u8>`? No — keep the default so all three
//! share the same behaviour, EXCEPT write a helper `total_bytes(items: &[&dyn Measurable])`.
//!
//! Check the tests for the exact signatures!

pub trait Measurable {
    fn len_bytes(&self) -> usize;

    fn is_empty(&self) -> bool {
        todo!()
    }

    fn describe(&self) -> String {
        todo!()
    }
}

// TODO: impl Measurable for &str, String, and Vec<u8>.

/// Sum `len_bytes()` across a heterogeneous slice of trait objects.
pub fn total_bytes(items: &[&dyn Measurable]) -> usize {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn str_and_string_measure_bytes() {
        let s = "héllo";
        assert_eq!(s.len_bytes(), 6);
        assert!(!s.is_empty());
        assert_eq!(s.describe(), "6 bytes");

        let owned = String::new();
        assert_eq!(owned.len_bytes(), 0);
        assert!(owned.is_empty());
        assert_eq!(owned.describe(), "empty");
    }

    #[test]
    fn vec_measures_bytes() {
        let v: Vec<u8> = vec![1, 2, 3, 4];
        assert_eq!(v.len_bytes(), 4);
        assert!(!v.is_empty());
        assert_eq!(v.describe(), "4 bytes");
    }

    #[test]
    fn heterogeneous_total() {
        let s: &str = "hi";
        let owned = String::from("rust");
        let buf = vec![0u8; 10];
        let items: [&dyn Measurable; 3] = [&s, &owned, &buf];
        assert_eq!(total_bytes(&items), 16);
        assert_eq!(total_bytes(&[]), 0);
    }
}

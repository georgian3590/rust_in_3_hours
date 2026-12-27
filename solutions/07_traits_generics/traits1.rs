//! # traits1 — Traits and default methods
//!
//! Reference solution.

pub trait Measurable {
    fn len_bytes(&self) -> usize;

    fn is_empty(&self) -> bool {
        self.len_bytes() == 0
    }

    fn describe(&self) -> String {
        if self.is_empty() {
            "empty".to_string()
        } else {
            format!("{} bytes", self.len_bytes())
        }
    }
}

impl Measurable for &str {
    fn len_bytes(&self) -> usize {
        self.len()
    }
}

impl Measurable for String {
    fn len_bytes(&self) -> usize {
        self.len()
    }
}

impl Measurable for Vec<u8> {
    fn len_bytes(&self) -> usize {
        self.len()
    }
}

pub fn total_bytes(items: &[&dyn Measurable]) -> usize {
    items.iter().map(|item| item.len_bytes()).sum()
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

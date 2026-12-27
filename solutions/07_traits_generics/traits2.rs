//! # traits2 — Generics, `where` clauses & `Display`
//!
//! Reference solution.

use std::fmt::{self, Display};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pair<T, U> {
    pub first: T,
    pub second: U,
}

impl<T, U> Display for Pair<T, U>
where
    T: Display,
    U: Display,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.first, self.second)
    }
}

pub fn largest<T: Ord>(items: &[T]) -> Option<&T> {
    items.iter().max()
}

pub fn join_display<T: Display>(items: &[T], sep: &str) -> String {
    items
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(sep)
}

pub fn intersect<T>(a: &[T], b: &[T]) -> Vec<T>
where
    T: PartialEq + Clone,
{
    let mut out = Vec::new();
    for item in a {
        if b.contains(item) && !out.contains(item) {
            out.push(item.clone());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pair_displays() {
        let p = Pair { first: "x", second: 42 };
        assert_eq!(p.to_string(), "(x, 42)");
        let nested = Pair { first: p, second: true };
        assert_eq!(nested.to_string(), "((x, 42), true)");
    }

    #[test]
    fn largest_generic() {
        assert_eq!(largest(&[3, 1, 9, 2]), Some(&9));
        assert_eq!(largest(&["pear", "apple", "plum"]), Some(&"plum"));
        assert_eq!(largest::<i32>(&[]), None);
    }

    #[test]
    fn joins_displayable() {
        assert_eq!(join_display(&[1, 2, 3], ", "), "1, 2, 3");
        let pairs = [Pair { first: 1, second: 'a' }, Pair { first: 2, second: 'b' }];
        assert_eq!(join_display(&pairs, " | "), "(1, a) | (2, b)");
        assert_eq!(join_display::<i32>(&[], ","), "");
    }

    #[test]
    fn intersects_slices() {
        assert_eq!(intersect(&[1, 2, 2, 3, 4], &[4, 2, 9]), vec![2, 4]);
        assert_eq!(intersect(&["a", "b"], &["c"]), Vec::<&str>::new());
    }
}

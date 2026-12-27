//! # intro1 — Hello, compiler
//!
//! Reference solution.

/// Returns a greeting like "Hello, Ferris!".
pub fn greeting(name: &str) -> String {
    // Inline format args capture variables directly: {name}
    format!("Hello, {name}!")
}

/// Returns 0 + 1 + 2 + ... + n.
pub fn count_up(n: u32) -> u32 {
    let mut total = 0;
    for i in 0..=n {
        total += i;
    }
    total
    // Idiomatic one-liner: (0..=n).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greets_by_name() {
        assert_eq!(greeting("Ferris"), "Hello, Ferris!");
    }

    #[test]
    fn counts() {
        assert_eq!(count_up(0), 0);
        assert_eq!(count_up(4), 10);
        assert_eq!(count_up(100), 5050);
    }
}

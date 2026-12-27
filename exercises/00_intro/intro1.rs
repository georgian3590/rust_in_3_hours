//! # intro1 — Hello, compiler
//!
//! Welcome! This file doesn't compile yet. Your job: make it compile and pass.
//!
//! 1. Run `cargo run -- run intro1` (or `cargo run -- watch`) and READ the error.
//!    Rust's compiler messages usually tell you exactly what to change.
//! 2. Fix `greeting` so it returns "Hello, <name>!".
//! 3. Fix `count_up` (hint: variables are immutable by default).
//!
//! Done when: `cargo run -- run intro1` prints "intro1 passed!".

/// Returns a greeting like "Hello, Ferris!".
/// `format!` works like `println!` but returns a `String` instead of printing.
pub fn greeting(name: &str) -> String {
    format!("Hello, {}!")
}

/// Returns 0 + 1 + 2 + ... + n.
pub fn count_up(n: u32) -> u32 {
    let total = 0;
    for i in 0..=n {
        total += i;
    }
    total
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

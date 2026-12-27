//! # basics1 — Everything is an expression
//!
//! Implement each function below. Replace every `todo!()`.
//!
//! Constraints (to practise the lesson's ideas):
//! - `classify` should be a single `match` expression with range patterns.
//! - `first_power_of_two_above` should use `loop` with `break <value>`.
//! - `abs_diff` should use `if` as an expression (no `return`).
//!
//! Run: `cargo run -- run basics1` or keep `cargo run -- watch` open.

/// Classify a temperature in °C:
/// below 0 → "freezing", 0..=15 → "cold", 16..=25 → "mild", above 25 → "hot".
pub fn classify(celsius: i32) -> &'static str {
    todo!()
}

/// Smallest power of two strictly greater than `n` (n < 2^31).
/// e.g. 0 → 1, 1 → 2, 5 → 8, 8 → 16.
pub fn first_power_of_two_above(n: u32) -> u32 {
    todo!()
}

/// The absolute difference between two unsigned numbers, without overflow.
/// e.g. abs_diff(3, 10) == 7, abs_diff(10, 3) == 7.
pub fn abs_diff(a: u64, b: u64) -> u64 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classify_ranges() {
        assert_eq!(classify(-40), "freezing");
        assert_eq!(classify(-1), "freezing");
        assert_eq!(classify(0), "cold");
        assert_eq!(classify(15), "cold");
        assert_eq!(classify(16), "mild");
        assert_eq!(classify(25), "mild");
        assert_eq!(classify(26), "hot");
        assert_eq!(classify(i32::MAX), "hot");
    }

    #[test]
    fn powers_of_two() {
        assert_eq!(first_power_of_two_above(0), 1);
        assert_eq!(first_power_of_two_above(1), 2);
        assert_eq!(first_power_of_two_above(5), 8);
        assert_eq!(first_power_of_two_above(8), 16);
        assert_eq!(first_power_of_two_above(1_000_000), 1_048_576);
    }

    #[test]
    fn abs_difference() {
        assert_eq!(abs_diff(3, 10), 7);
        assert_eq!(abs_diff(10, 3), 7);
        assert_eq!(abs_diff(0, u64::MAX), u64::MAX);
        assert_eq!(abs_diff(42, 42), 0);
    }
}

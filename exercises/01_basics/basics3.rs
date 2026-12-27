//! # basics3 — Shadowing, loops & labels
//!
//! Implement the functions below.
//!
//! - `parse_celsius` should use shadowing: trim, then strip the suffix, then parse,
//!   each step re-binding the same name `input`.
//! - `find_first_negative` should use a labeled `break 'outer`.
//! - `collatz_steps` should use a `while` loop.

/// Parse strings like "  21.5C " or "-3c" into an f64.
/// Steps: trim whitespace, remove one trailing 'C' or 'c' if present, parse.
/// You may `.unwrap()` the parse: inputs in tests are always valid.
/// Useful: `str::trim`, `str::strip_suffix`, `Option::unwrap_or`, `str::parse::<f64>`.
pub fn parse_celsius(input: &str) -> f64 {
    todo!()
}

/// Return the (row, col) of the first negative number scanning row by row,
/// or `None` if there isn't one.
pub fn find_first_negative(grid: &[[i32; 4]]) -> Option<(usize, usize)> {
    todo!()
}

/// Number of steps for the Collatz sequence starting at `n` to reach 1.
/// If n is even → n / 2, otherwise → 3n + 1. collatz_steps(1) == 0.
pub fn collatz_steps(n: u64) -> u32 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_temperatures() {
        assert_eq!(parse_celsius("  21.5C "), 21.5);
        assert_eq!(parse_celsius("-3c"), -3.0);
        assert_eq!(parse_celsius("100"), 100.0);
    }

    #[test]
    fn finds_negative() {
        let grid = [[1, 2, 3, 4], [5, 6, -7, 8], [-9, 0, 0, 0]];
        assert_eq!(find_first_negative(&grid), Some((1, 2)));
        assert_eq!(find_first_negative(&[[1, 1, 1, 1]]), None);
        assert_eq!(find_first_negative(&[]), None);
    }

    #[test]
    fn collatz() {
        assert_eq!(collatz_steps(1), 0);
        assert_eq!(collatz_steps(6), 8);
        assert_eq!(collatz_steps(27), 111);
    }
}

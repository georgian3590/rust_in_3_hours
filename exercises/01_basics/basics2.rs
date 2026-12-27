//! # basics2 — Numbers without surprises
//!
//! Rust never converts numeric types implicitly, and overflow is a bug unless
//! you say otherwise. Implement the functions below.
//!
//! You'll need: `as` casts, `checked_mul`, `wrapping_*` / `saturating_*`,
//! tuples, and slices (`&[T]`, iterate with `for x in xs`).

/// Mean of the values as an `f64`. An empty slice returns 0.0.
/// e.g. average(&[1, 2, 3, 4]) == 2.5
pub fn average(xs: &[i32]) -> f64 {
    todo!()
}

/// n! as a u64, or `None` if it would overflow.
/// e.g. checked_factorial(5) == Some(120), checked_factorial(21) == None.
/// Tip: `a.checked_mul(b)` returns `Option<u64>`. A `match` on it, or the
/// `?` operator inside a function returning Option, both work.
pub fn checked_factorial(n: u32) -> Option<u64> {
    todo!()
}

/// Return (min, max) of a non-empty slice in a single pass.
/// e.g. min_max(&[3, -1, 7]) == (-1, 7)
pub fn min_max(xs: &[i64]) -> (i64, i64) {
    todo!()
}

/// An 8-bit "odometer": adds `km` to `reading`, rolling over past 255.
/// e.g. odometer(250, 10) == 4
pub fn odometer(reading: u8, km: u8) -> u8 {
    todo!()
}

/// A volume knob that clamps at 0 and 100 (stored as u8).
/// `delta` may be negative. e.g. volume(95, 10) == 100, volume(3, -10) == 0
pub fn volume(current: u8, delta: i16) -> u8 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn averages() {
        assert_eq!(average(&[1, 2, 3, 4]), 2.5);
        assert_eq!(average(&[]), 0.0);
        assert_eq!(average(&[i32::MAX, i32::MAX]), i32::MAX as f64);
    }

    #[test]
    fn factorials() {
        assert_eq!(checked_factorial(0), Some(1));
        assert_eq!(checked_factorial(5), Some(120));
        assert_eq!(checked_factorial(20), Some(2_432_902_008_176_640_000));
        assert_eq!(checked_factorial(21), None);
    }

    #[test]
    fn min_and_max() {
        assert_eq!(min_max(&[3, -1, 7]), (-1, 7));
        assert_eq!(min_max(&[5]), (5, 5));
        assert_eq!(min_max(&[i64::MIN, 0, i64::MAX]), (i64::MIN, i64::MAX));
    }

    #[test]
    fn odometer_wraps() {
        assert_eq!(odometer(250, 10), 4);
        assert_eq!(odometer(0, 255), 255);
        assert_eq!(odometer(255, 1), 0);
    }

    #[test]
    fn volume_clamps() {
        assert_eq!(volume(95, 10), 100);
        assert_eq!(volume(3, -10), 0);
        assert_eq!(volume(50, -20), 30);
        assert_eq!(volume(0, i16::MAX), 100);
        assert_eq!(volume(100, i16::MIN), 0);
    }
}

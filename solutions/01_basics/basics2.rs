//! # basics2 — Numbers without surprises
//!
//! Reference solution.

pub fn average(xs: &[i32]) -> f64 {
    if xs.is_empty() {
        return 0.0;
    }
    let sum: i64 = xs.iter().map(|&x| x as i64).sum();
    sum as f64 / xs.len() as f64
}

pub fn checked_factorial(n: u32) -> Option<u64> {
    let mut acc: u64 = 1;
    for k in 1..=n as u64 {
        acc = acc.checked_mul(k)?;
    }
    Some(acc)
}

pub fn min_max(xs: &[i64]) -> (i64, i64) {
    let (mut lo, mut hi) = (xs[0], xs[0]);
    for &x in xs {
        if x < lo {
            lo = x;
        }
        if x > hi {
            hi = x;
        }
    }
    (lo, hi)
}

pub fn odometer(reading: u8, km: u8) -> u8 {
    reading.wrapping_add(km)
}

pub fn volume(current: u8, delta: i16) -> u8 {
    (current as i16).saturating_add(delta).clamp(0, 100) as u8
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

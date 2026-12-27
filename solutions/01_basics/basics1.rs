//! # basics1 — Everything is an expression
//!
//! Reference solution.

pub fn classify(celsius: i32) -> &'static str {
    match celsius {
        i32::MIN..=-1 => "freezing",
        0..=15 => "cold",
        16..=25 => "mild",
        _ => "hot",
    }
}

pub fn first_power_of_two_above(n: u32) -> u32 {
    let mut p = 1;
    loop {
        if p > n {
            break p;
        }
        p *= 2;
    }
    // Idiomatic: (n + 1).next_power_of_two()
}

pub fn abs_diff(a: u64, b: u64) -> u64 {
    if a > b { a - b } else { b - a }
    // std also has a.abs_diff(b)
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

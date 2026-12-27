//! # errors1 — Combinators instead of match
//!
//! Reference solution.

use std::num::ParseIntError;

pub fn parse_port(s: &str) -> Option<u16> {
    // `parse::<u16>()` already rejects negatives and values > 65535.
    s.trim().parse::<u16>().ok().filter(|&p| p != 0)
}

pub fn user_age(users: &[(&str, u32)], name: &str) -> Result<u32, String> {
    users
        .iter()
        .find(|(n, _)| *n == name)
        .map(|&(_, age)| age)
        // `_else`: only allocate the message on the failure path.
        .ok_or_else(|| format!("no user named {name}"))
}

pub fn setting_or(raw: Option<&str>, default: i64) -> i64 {
    raw.and_then(|s| s.parse().ok()).unwrap_or(default)
}

pub fn parse_optional(raw: Option<&str>) -> Result<Option<i32>, ParseIntError> {
    // Option<Result<i32, E>> -> Result<Option<i32>, E>
    raw.map(str::parse::<i32>).transpose()
}

pub fn first_even_doubled(xs: &[i32]) -> Option<i32> {
    xs.iter()
        .copied()
        .find(|x| x % 2 == 0)
        .and_then(|x| x.checked_mul(2))
}

pub fn render(r: Result<u32, String>) -> String {
    r.map(|v| format!("ok: {v}"))
        .unwrap_or_else(|e| format!("error: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn port_parses_and_trims() {
        assert_eq!(parse_port("8080"), Some(8080));
        assert_eq!(parse_port(" 443\n"), Some(443));
        assert_eq!(parse_port("65535"), Some(65535));
    }

    #[test]
    fn port_rejects_zero_garbage_and_overflow() {
        assert_eq!(parse_port("0"), None);
        assert_eq!(parse_port("http"), None);
        assert_eq!(parse_port(""), None);
        assert_eq!(parse_port("65536"), None);
        assert_eq!(parse_port("-1"), None);
    }

    #[test]
    fn user_age_found_and_missing() {
        let users = [("ana", 31), ("bo", 25), ("cy", 47)];
        assert_eq!(user_age(&users, "bo"), Ok(25));
        assert_eq!(user_age(&users, "cy"), Ok(47));
        assert_eq!(user_age(&users, "dee"), Err("no user named dee".to_string()));
        assert_eq!(user_age(&[], "ana"), Err("no user named ana".to_string()));
    }

    #[test]
    fn setting_falls_back() {
        assert_eq!(setting_or(Some("12"), 5), 12);
        assert_eq!(setting_or(Some("-3"), 5), -3);
        assert_eq!(setting_or(Some("abc"), 5), 5);
        assert_eq!(setting_or(Some(""), 5), 5);
        assert_eq!(setting_or(None, 5), 5);
    }

    #[test]
    fn optional_field_transposes() {
        assert_eq!(parse_optional(None), Ok(None));
        assert_eq!(parse_optional(Some("-7")), Ok(Some(-7)));
        assert_eq!(parse_optional(Some("0")), Ok(Some(0)));
        let err = parse_optional(Some("x")).unwrap_err();
        assert_eq!(err.to_string(), "invalid digit found in string");
    }

    #[test]
    fn first_even_doubled_cases() {
        assert_eq!(first_even_doubled(&[1, 3, 4, 6]), Some(8));
        assert_eq!(first_even_doubled(&[-2]), Some(-4));
        assert_eq!(first_even_doubled(&[0, 2]), Some(0));
        assert_eq!(first_even_doubled(&[1, 3, 5]), None);
        assert_eq!(first_even_doubled(&[]), None);
    }

    #[test]
    fn first_even_doubled_overflow_is_none() {
        // The FIRST even number overflows; we don't keep searching.
        assert_eq!(first_even_doubled(&[i32::MAX - 1, 2]), None);
    }

    #[test]
    fn render_both_variants() {
        assert_eq!(render(Ok(3)), "ok: 3");
        assert_eq!(render(Ok(0)), "ok: 0");
        assert_eq!(render(Err("boom".to_string())), "error: boom");
    }
}

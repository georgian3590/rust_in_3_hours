//! # errors1 — Combinators instead of match
//!
//! Implement each function below. Replace every `todo!()`.
//!
//! Constraint: **no `match`, no `if let`, no `?`** in this file. Each body should
//! be a single chain of `Option`/`Result` combinators. This is how idiomatic
//! Rust reads, and it trains you to see `Option`/`Result` as values you
//! transform, not as branches you write by hand.
//!
//! You'll need: `ok`, `filter`, `map`, `and_then`, `ok_or_else`, `unwrap_or`,
//! `unwrap_or_else`, `transpose`, `checked_mul`, `Iterator::find`.

use std::num::ParseIntError;

/// Parse a TCP port. Surrounding whitespace is allowed; port 0 is rejected.
///
/// ```text
/// parse_port(" 8080 ") == Some(8080)
/// parse_port("0")      == None
/// parse_port("70000")  == None   // doesn't fit in u16
/// ```
pub fn parse_port(s: &str) -> Option<u16> {
    todo!()
}

/// Look up a user's age by name. If there's no such user, return
/// `Err(format!("no user named {name}"))`.
///
/// ```text
/// user_age(&[("ana", 31)], "ana") == Ok(31)
/// user_age(&[("ana", 31)], "bob") == Err("no user named bob".to_string())
/// ```
pub fn user_age(users: &[(&str, u32)], name: &str) -> Result<u32, String> {
    todo!()
}

/// Read an optional setting: if it's present AND parses as an `i64`, use it,
/// otherwise fall back to `default`.
///
/// ```text
/// setting_or(Some("12"), 5)  == 12
/// setting_or(Some("abc"), 5) == 5
/// setting_or(None, 5)        == 5
/// ```
pub fn setting_or(raw: Option<&str>, default: i64) -> i64 {
    todo!()
}

/// An optional field that must be valid *if present*:
/// `None` is fine (`Ok(None)`), `Some("7")` is `Ok(Some(7))`, and
/// `Some("x")` is the parse error.
///
/// ```text
/// parse_optional(None)       == Ok(None)
/// parse_optional(Some("-7")) == Ok(Some(-7))
/// parse_optional(Some("x"))  is Err(..)
/// ```
pub fn parse_optional(raw: Option<&str>) -> Result<Option<i32>, ParseIntError> {
    todo!()
}

/// Find the first even number and double it. `None` if there's no even
/// number, or if doubling would overflow.
///
/// ```text
/// first_even_doubled(&[1, 3, 4, 6]) == Some(8)
/// first_even_doubled(&[1, 3])       == None
/// ```
pub fn first_even_doubled(xs: &[i32]) -> Option<i32> {
    todo!()
}

/// Render a result for a log line: `Ok(v)` → `"ok: v"`, `Err(e)` → `"error: e"`.
///
/// ```text
/// render(Ok(3))                 == "ok: 3"
/// render(Err("boom".into()))    == "error: boom"
/// ```
pub fn render(r: Result<u32, String>) -> String {
    todo!()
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

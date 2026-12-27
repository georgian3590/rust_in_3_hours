//! # errors2 — A real error type for `?`
//!
//! Parse human durations like `"1h30m"`, `"45s"` or `"2h 5m 10s"` into a number
//! of seconds, with an error type that callers can match on, print, and chain.
//!
//! Your tasks:
//! 1. Implement `Display` for `DurationError` (exact messages are in the docs below).
//! 2. Implement `std::error::Error` for it, overriding `source()` so that
//!    `BadNumber` exposes the underlying `ParseIntError`.
//! 3. Implement `From<ParseIntError>` so that `?` converts automatically.
//! 4. Implement `parse_duration` using `?` on `str::parse` (no `map_err`!).
//!
//! Concepts: custom error enums, `Display` + `Error` + `From`, `?` calling
//! `From::from`, error sources, `Box<dyn Error>` conversion.

use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

/// Everything that can go wrong while parsing a duration.
#[derive(Debug, PartialEq, Eq)]
pub enum DurationError {
    /// The input was empty (or only whitespace).
    /// Display: `empty duration`
    Empty,
    /// Digits at the end with no unit after them, e.g. `"90"` or `"1h30"`.
    /// Holds the dangling digits. Display: `number `90` has no unit`
    MissingUnit(String),
    /// A character that is not a digit, whitespace, `h`, `m` or `s`.
    /// Display: `unknown unit `d` (expected h, m or s)`
    UnknownUnit(char),
    /// A number that doesn't parse as a `u32`: a unit with no digits before it
    /// (`"h"`), or a number that is too large.
    /// Display: `invalid number` (the details live in `source()`)
    BadNumber(ParseIntError),
}

impl fmt::Display for DurationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

impl Error for DurationError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        todo!()
    }
}

impl From<ParseIntError> for DurationError {
    fn from(e: ParseIntError) -> Self {
        todo!()
    }
}

/// Parse a duration into seconds.
///
/// Rules:
/// - A duration is a sequence of `<number><unit>` parts; units are lowercase
///   `h` (3600 s), `m` (60 s) and `s` (1 s). Parts may appear in any order and
///   repeat; they are summed.
/// - Whitespace anywhere is ignored.
/// - Each number must fit in a `u32`. Use `digits.parse::<u32>()?`.
/// - Check the unit character *before* parsing the number in front of it,
///   so `"5d"` is `UnknownUnit('d')`.
///
/// ```text
/// parse_duration("1h30m")      == Ok(5400)
/// parse_duration(" 2h 5m 10s") == Ok(7510)
/// parse_duration("90")         == Err(DurationError::MissingUnit("90".into()))
/// parse_duration("5d")         == Err(DurationError::UnknownUnit('d'))
/// ```
pub fn parse_duration(input: &str) -> Result<u64, DurationError> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_single_units() {
        assert_eq!(parse_duration("45s"), Ok(45));
        assert_eq!(parse_duration("3m"), Ok(180));
        assert_eq!(parse_duration("2h"), Ok(7200));
        assert_eq!(parse_duration("0s"), Ok(0));
    }

    #[test]
    fn parses_combinations_in_any_order() {
        assert_eq!(parse_duration("1h30m"), Ok(5400));
        assert_eq!(parse_duration("1h2m3s"), Ok(3723));
        assert_eq!(parse_duration("3s2m1h"), Ok(3723));
        assert_eq!(parse_duration("1m1m"), Ok(120));
        assert_eq!(parse_duration("007s"), Ok(7));
    }

    #[test]
    fn ignores_whitespace() {
        assert_eq!(parse_duration(" 2h 5m 10s "), Ok(7510));
        assert_eq!(parse_duration("1 0m"), Ok(600));
    }

    #[test]
    fn large_values_do_not_overflow_u64() {
        // u32::MAX hours fits comfortably in u64 seconds.
        assert_eq!(parse_duration("4294967295h"), Ok(4_294_967_295 * 3600));
    }

    #[test]
    fn empty_input() {
        assert_eq!(parse_duration(""), Err(DurationError::Empty));
        assert_eq!(parse_duration("  \t"), Err(DurationError::Empty));
    }

    #[test]
    fn missing_unit() {
        assert_eq!(parse_duration("90"), Err(DurationError::MissingUnit("90".into())));
        assert_eq!(parse_duration("1h30"), Err(DurationError::MissingUnit("30".into())));
    }

    #[test]
    fn unknown_unit() {
        assert_eq!(parse_duration("5d"), Err(DurationError::UnknownUnit('d')));
        assert_eq!(parse_duration("1H"), Err(DurationError::UnknownUnit('H')));
        assert_eq!(parse_duration("-5m"), Err(DurationError::UnknownUnit('-')));
        assert_eq!(parse_duration("1h½"), Err(DurationError::UnknownUnit('½')));
    }

    #[test]
    fn bad_number_wraps_parse_int_error() {
        let no_digits = "".parse::<u32>().unwrap_err();
        assert_eq!(parse_duration("h"), Err(DurationError::BadNumber(no_digits)));
        let too_big = "99999999999".parse::<u32>().unwrap_err();
        assert_eq!(parse_duration("99999999999s"), Err(DurationError::BadNumber(too_big)));
    }

    #[test]
    fn display_messages() {
        assert_eq!(DurationError::Empty.to_string(), "empty duration");
        assert_eq!(
            DurationError::MissingUnit("90".into()).to_string(),
            "number `90` has no unit"
        );
        assert_eq!(
            DurationError::UnknownUnit('d').to_string(),
            "unknown unit `d` (expected h, m or s)"
        );
        let e = parse_duration("99999999999s").unwrap_err();
        assert_eq!(e.to_string(), "invalid number");
    }

    #[test]
    fn source_exposes_the_cause() {
        let e = parse_duration("99999999999s").unwrap_err();
        let cause = e.source().expect("BadNumber should have a source");
        assert_eq!(cause.to_string(), "number too large to fit in target type");
        assert!(cause.downcast_ref::<ParseIntError>().is_some());

        assert!(DurationError::Empty.source().is_none());
        assert!(DurationError::UnknownUnit('x').source().is_none());
    }

    #[test]
    fn question_mark_converts_via_from() {
        fn parse_minutes(s: &str) -> Result<u64, DurationError> {
            let m: u32 = s.parse()?; // needs From<ParseIntError> for DurationError
            Ok(u64::from(m) * 60)
        }
        assert_eq!(parse_minutes("2"), Ok(120));
        assert!(matches!(parse_minutes("x"), Err(DurationError::BadNumber(_))));
    }

    #[test]
    fn converts_into_box_dyn_error() {
        fn run(s: &str) -> Result<u64, Box<dyn Error>> {
            Ok(parse_duration(s)?) // DurationError -> Box<dyn Error> (needs the Error impl)
        }
        assert_eq!(run("1m").unwrap(), 60);
        assert_eq!(run("1x").unwrap_err().to_string(), "unknown unit `x` (expected h, m or s)");
    }
}

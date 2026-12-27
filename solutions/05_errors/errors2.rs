//! # errors2 — A real error type for `?`
//!
//! Reference solution.

use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug, PartialEq, Eq)]
pub enum DurationError {
    Empty,
    MissingUnit(String),
    UnknownUnit(char),
    BadNumber(ParseIntError),
}

impl fmt::Display for DurationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DurationError::Empty => write!(f, "empty duration"),
            DurationError::MissingUnit(digits) => write!(f, "number `{digits}` has no unit"),
            DurationError::UnknownUnit(c) => write!(f, "unknown unit `{c}` (expected h, m or s)"),
            // Don't repeat the cause here: reporters print the source chain.
            DurationError::BadNumber(_) => write!(f, "invalid number"),
        }
    }
}

impl Error for DurationError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            DurationError::BadNumber(e) => Some(e),
            _ => None,
        }
    }
}

impl From<ParseIntError> for DurationError {
    fn from(e: ParseIntError) -> Self {
        DurationError::BadNumber(e)
    }
}

pub fn parse_duration(input: &str) -> Result<u64, DurationError> {
    let compact: String = input.chars().filter(|c| !c.is_whitespace()).collect();
    if compact.is_empty() {
        return Err(DurationError::Empty);
    }

    let mut total: u64 = 0;
    let mut digits = String::new();
    for c in compact.chars() {
        if c.is_ascii_digit() {
            digits.push(c);
            continue;
        }
        let unit_secs = match c {
            'h' => 3600,
            'm' => 60,
            's' => 1,
            other => return Err(DurationError::UnknownUnit(other)),
        };
        let n: u32 = digits.parse()?; // ParseIntError -> DurationError via From
        total += u64::from(n) * unit_secs;
        digits.clear();
    }

    if !digits.is_empty() {
        return Err(DurationError::MissingUnit(digits));
    }
    Ok(total)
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

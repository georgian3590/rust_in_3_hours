//! # errors3 — ★ A validation pipeline
//!
//! Reference solution.

use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug, PartialEq, Eq)]
pub struct User {
    pub name: String,
    pub age: u8,
    pub email: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum FieldError {
    WrongFieldCount(usize),
    Empty(&'static str),
    BadAge(ParseIntError),
    BadEmail(String),
}

impl fmt::Display for FieldError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FieldError::WrongFieldCount(n) => write!(f, "expected 3 fields, found {n}"),
            FieldError::Empty(field) => write!(f, "field `{field}` is empty"),
            // Deliberately NOT including the ParseIntError text: it's the source.
            FieldError::BadAge(_) => write!(f, "invalid age"),
            FieldError::BadEmail(e) => write!(f, "invalid email `{e}`"),
        }
    }
}

impl Error for FieldError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            FieldError::BadAge(e) => Some(e),
            _ => None,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct RecordError {
    pub line: usize,
    pub kind: FieldError,
}

impl fmt::Display for RecordError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid record on line {}", self.line)
    }
}

impl Error for RecordError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.kind)
    }
}

pub fn parse_user(line: &str) -> Result<User, FieldError> {
    let fields: Vec<&str> = line.split(',').map(str::trim).collect();
    let [name, age, email] = fields[..] else {
        return Err(FieldError::WrongFieldCount(fields.len()));
    };
    if name.is_empty() {
        return Err(FieldError::Empty("name"));
    }
    if age.is_empty() {
        return Err(FieldError::Empty("age"));
    }
    if email.is_empty() {
        return Err(FieldError::Empty("email"));
    }
    let age: u8 = age.parse().map_err(FieldError::BadAge)?;
    match email.split_once('@') {
        Some((local, domain)) if !local.is_empty() && !domain.is_empty() => {}
        _ => return Err(FieldError::BadEmail(email.to_string())),
    }
    Ok(User { name: name.to_string(), age, email: email.to_string() })
}

/// The non-skipped lines, with 1-based line numbers. Shared by both entry points.
fn records(input: &str) -> impl Iterator<Item = (usize, &str)> {
    input
        .lines()
        .enumerate()
        .map(|(i, line)| (i + 1, line))
        .filter(|(_, line)| {
            let t = line.trim();
            !t.is_empty() && !t.starts_with('#')
        })
}

fn parse_record(line: usize, text: &str) -> Result<User, RecordError> {
    parse_user(text).map_err(|kind| RecordError { line, kind })
}

pub fn parse_users(input: &str) -> Result<Vec<User>, RecordError> {
    // Collecting into Result short-circuits: later lines are never parsed.
    records(input).map(|(n, l)| parse_record(n, l)).collect()
}

pub fn validate_users(input: &str) -> (Vec<User>, Vec<RecordError>) {
    let mut users = Vec::new();
    let mut errors = Vec::new();
    for (n, l) in records(input) {
        match parse_record(n, l) {
            Ok(u) => users.push(u),
            Err(e) => errors.push(e),
        }
    }
    (users, errors)
}

pub fn error_chain(err: &dyn Error) -> Vec<String> {
    // `|&e|` copies the inner `&dyn Error` out. With `|e|` you'd call source()
    // through a `&&dyn Error` that only lives for the closure call.
    std::iter::successors(Some(err), |&e| e.source())
        .map(|e| e.to_string())
        .collect()
}

pub fn failing_line(err: &(dyn Error + 'static)) -> Option<usize> {
    err.downcast_ref::<RecordError>().map(|r| r.line)
}

pub fn total_age(input: &str) -> Result<u32, Box<dyn Error>> {
    let users = parse_users(input)?; // RecordError -> Box<dyn Error> via From
    if users.is_empty() {
        return Err("no users".into());
    }
    Ok(users.iter().map(|u| u32::from(u.age)).sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn user(name: &str, age: u8, email: &str) -> User {
        User { name: name.into(), age, email: email.into() }
    }

    fn bad_age(s: &str) -> FieldError {
        FieldError::BadAge(s.parse::<u8>().unwrap_err())
    }

    const GOOD: &str = "\
# name, age, email
ana, 31, ana@example.com

bo,25,bo@example.org
";

    #[test]
    fn parse_users_all_good_skips_comments_and_blanks() {
        assert_eq!(
            parse_users(GOOD),
            Ok(vec![user("ana", 31, "ana@example.com"), user("bo", 25, "bo@example.org")])
        );
        assert_eq!(parse_users(""), Ok(vec![]));
        assert_eq!(parse_users("# only a comment\n   \n"), Ok(vec![]));
    }

    #[test]
    fn parse_users_fails_fast_with_line_number() {
        let input = "ana,31,ana@x.io\n\n# comment\nbo,abc,bo@x.io\ncy,,cy@x.io";
        assert_eq!(parse_users(input), Err(RecordError { line: 4, kind: bad_age("abc") }));
    }

    #[test]
    fn parse_users_reports_each_kind_of_field_error() {
        assert_eq!(
            parse_users("ana,31"),
            Err(RecordError { line: 1, kind: FieldError::WrongFieldCount(2) })
        );
        assert_eq!(
            parse_users("ok,1,a@b\n ,31,x@y"),
            Err(RecordError { line: 2, kind: FieldError::Empty("name") })
        );
        assert_eq!(
            parse_users("ana,300,a@b"),
            Err(RecordError { line: 1, kind: bad_age("300") })
        );
        assert_eq!(
            parse_users("ana,30,@b"),
            Err(RecordError { line: 1, kind: FieldError::BadEmail("@b".into()) })
        );
    }

    #[test]
    fn validate_users_collects_everything() {
        let input = "ana,31,ana@x.io\nbo,abc,bo@x.io\n# skip\ncy,40,cy@x.io\ndee,22\n";
        let (users, errors) = validate_users(input);
        assert_eq!(users, vec![user("ana", 31, "ana@x.io"), user("cy", 40, "cy@x.io")]);
        assert_eq!(
            errors,
            vec![
                RecordError { line: 2, kind: bad_age("abc") },
                RecordError { line: 5, kind: FieldError::WrongFieldCount(2) },
            ]
        );
    }

    #[test]
    fn validate_users_empty_input() {
        assert_eq!(validate_users(""), (vec![], vec![]));
    }

    #[test]
    fn sources_form_a_chain() {
        let err = RecordError { line: 7, kind: bad_age("-1") };
        let field = err.source().expect("RecordError always has a source");
        assert_eq!(field.to_string(), "invalid age");
        let root = field.source().expect("BadAge has a source");
        assert_eq!(root.to_string(), "invalid digit found in string");
        assert!(root.source().is_none());

        assert!(FieldError::Empty("name").source().is_none());
        assert!(FieldError::WrongFieldCount(1).source().is_none());
    }

    #[test]
    fn error_chain_walks_all_levels() {
        let err = parse_users("a,1,a@b\nbo,abc,bo@x.io").unwrap_err();
        assert_eq!(
            error_chain(&err),
            vec!["invalid record on line 2", "invalid age", "invalid digit found in string"]
        );
        let shallow = RecordError { line: 1, kind: FieldError::BadEmail("nope".into()) };
        assert_eq!(error_chain(&shallow), vec!["invalid record on line 1", "invalid email `nope`"]);
        let leaf = "x".parse::<u8>().unwrap_err();
        assert_eq!(error_chain(&leaf), vec!["invalid digit found in string"]);
    }

    #[test]
    fn failing_line_downcasts() {
        let rec = RecordError { line: 3, kind: FieldError::Empty("age") };
        assert_eq!(failing_line(&rec), Some(3));
        let other = "x".parse::<u8>().unwrap_err();
        assert_eq!(failing_line(&other), None);
        // A FieldError is an Error, but not a RecordError.
        assert_eq!(failing_line(&FieldError::Empty("age")), None);
    }

    #[test]
    fn total_age_happy_path() {
        assert_eq!(total_age(GOOD).unwrap(), 56);
        // Sum must not overflow u8.
        assert_eq!(total_age("a,200,a@b\nb,200,b@c").unwrap(), 400);
    }

    #[test]
    fn total_age_propagates_record_error_in_a_box() {
        let err = total_age("ana,31,a@b\nbo,x,b@c").unwrap_err();
        assert_eq!(err.to_string(), "invalid record on line 2");
        assert_eq!(failing_line(err.as_ref()), Some(2));
        let rec = err.downcast_ref::<RecordError>().expect("should be a RecordError");
        assert_eq!(rec.kind, bad_age("x"));
    }

    #[test]
    fn total_age_with_no_users_is_an_error() {
        let err = total_age("# nobody here\n").unwrap_err();
        assert_eq!(err.to_string(), "no users");
        assert_eq!(failing_line(err.as_ref()), None);
    }
}

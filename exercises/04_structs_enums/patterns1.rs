//! # patterns1 — Slice patterns, guards, `@` bindings & nested enums ★
//!
//! Practise Rust's most expressive pattern features. Each function has a
//! concise, idiomatic `match` solution.

/// Inspect a slice of integers using slice patterns:
/// - `[]` -> `"empty"`
/// - `[x]` -> `"single:<x>"`
/// - `[a, b]` where `a == b` -> `"pair-equal:<a>"`
/// - `[a, b]` otherwise -> `"pair:<a>,<b>"`
/// - `[first, .., last]` where `first < last` -> `"rising:<first>..<last>"`
/// - `[first, .., last]` where `first > last` -> `"falling:<first>..<last>"`
/// - `[first, .., last]` otherwise -> `"flat:<first>"`
pub fn describe_slice(xs: &[i32]) -> String {
    todo!()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Header {
    Auth { user: String, admin: bool },
    Retry(u32),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Packet {
    pub status: u16,
    pub header: Option<Header>,
}

/// Classify a `Packet` using nested destructuring, `@` bindings, `|` and guards:
/// - status in `200..=299` AND `header` is `Some(Header::Auth { admin: true, user })`
///   -> `"admin-ok:<user>"`
/// - status in `200..=299` AND `header` is `Some(Header::Auth { user, .. })`
///   -> `"user-ok:<user>"`
/// - status `429` or `503` AND `header` is `Some(Header::Retry(secs))` with `secs <= 60`
///   -> `"retry-soon:<status>:<secs>"`
/// - status `401` or `403` -> `"denied:<status>"`
/// - status in `500..=599` -> `"server-error:<status>"`
/// - anything else -> `"other:<status>"`
pub fn route_packet(pkt: &Packet) -> String {
    todo!()
}

/// Return `Some(sum)` if `xs` starts with a strictly positive number followed
/// by any middle elements ending in that same number (at least 2 elements).
/// Otherwise `None`. Use a slice pattern with a guard.
///
/// ```text
/// bookend_sum(&[3, 1, 2, 3]) == Some(9)
/// bookend_sum(&[5, 5])       == Some(10)
/// bookend_sum(&[-1, -1])     == None
/// bookend_sum(&[5])          == None
/// ```
pub fn bookend_sum(xs: &[i32]) -> Option<i32> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn describes_slices() {
        assert_eq!(describe_slice(&[]), "empty");
        assert_eq!(describe_slice(&[7]), "single:7");
        assert_eq!(describe_slice(&[4, 4]), "pair-equal:4");
        assert_eq!(describe_slice(&[4, 9]), "pair:4,9");
        assert_eq!(describe_slice(&[1, 99, 5]), "rising:1..5");
        assert_eq!(describe_slice(&[9, 1, 2]), "falling:9..2");
        assert_eq!(describe_slice(&[3, 10, 3]), "flat:3");
    }

    #[test]
    fn routes_packets() {
        let p1 = Packet {
            status: 200,
            header: Some(Header::Auth { user: "root".into(), admin: true }),
        };
        assert_eq!(route_packet(&p1), "admin-ok:root");

        let p2 = Packet {
            status: 201,
            header: Some(Header::Auth { user: "ada".into(), admin: false }),
        };
        assert_eq!(route_packet(&p2), "user-ok:ada");

        let p3 = Packet { status: 429, header: Some(Header::Retry(15)) };
        assert_eq!(route_packet(&p3), "retry-soon:429:15");

        let p4 = Packet { status: 503, header: Some(Header::Retry(120)) };
        assert_eq!(route_packet(&p4), "server-error:503");

        let p5 = Packet { status: 403, header: None };
        assert_eq!(route_packet(&p5), "denied:403");

        let p6 = Packet { status: 204, header: None };
        assert_eq!(route_packet(&p6), "other:204");
    }

    #[test]
    fn bookends() {
        assert_eq!(bookend_sum(&[3, 1, 2, 3]), Some(9));
        assert_eq!(bookend_sum(&[5, 5]), Some(10));
        assert_eq!(bookend_sum(&[-1, 2, -1]), None);
        assert_eq!(bookend_sum(&[5]), None);
        assert_eq!(bookend_sum(&[]), None);
        assert_eq!(bookend_sum(&[1, 2, 3]), None);
    }
}

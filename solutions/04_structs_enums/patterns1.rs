//! # patterns1 — Slice patterns, guards, `@` bindings & nested enums ★
//!
//! Reference solution.

pub fn describe_slice(xs: &[i32]) -> String {
    match xs {
        [] => "empty".into(),
        [x] => format!("single:{x}"),
        [a, b] if a == b => format!("pair-equal:{a}"),
        [a, b] => format!("pair:{a},{b}"),
        [first, .., last] if first < last => format!("rising:{first}..{last}"),
        [first, .., last] if first > last => format!("falling:{first}..{last}"),
        [first, ..] => format!("flat:{first}"),
    }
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

pub fn route_packet(pkt: &Packet) -> String {
    match pkt {
        Packet {
            status: 200..=299,
            header: Some(Header::Auth { admin: true, user }),
        } => format!("admin-ok:{user}"),
        Packet {
            status: 200..=299,
            header: Some(Header::Auth { user, .. }),
        } => format!("user-ok:{user}"),
        Packet {
            status: code @ (429 | 503),
            header: Some(Header::Retry(secs)),
        } if *secs <= 60 => format!("retry-soon:{code}:{secs}"),
        Packet { status: code @ (401 | 403), .. } => format!("denied:{code}"),
        Packet { status: code @ 500..=599, .. } => format!("server-error:{code}"),
        Packet { status, .. } => format!("other:{status}"),
    }
}

pub fn bookend_sum(xs: &[i32]) -> Option<i32> {
    match xs {
        [first, .., last] if *first > 0 && first == last => Some(xs.iter().sum()),
        _ => None,
    }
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

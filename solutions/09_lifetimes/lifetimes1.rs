//! # lifetimes1 — Make the borrow relationships explicit
//!
//! Reference solution.

pub fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

// `b` gets its own lifetime (elided), so the return value only borrows from `a`.
pub fn first_of<'a>(a: &'a str, _b: &str) -> &'a str {
    a
}

// `sep` is independent of `'a`, so callers can drop `sep` immediately.
pub fn before_sep<'a>(text: &'a str, sep: &str) -> &'a str {
    match text.find(sep) {
        Some(idx) => &text[..idx],
        None => text,
    }
}

// Separate lifetimes `'p` and `'l` allow `prefix` to drop while `label` lives on.
pub struct Tag<'p, 'l> {
    pub prefix: &'p str,
    pub label: &'l str,
}

impl<'p, 'l> Tag<'p, 'l> {
    // Returning `&'l str` instead of elided `&self` lifetime lets `out` outlive `tag`.
    pub fn label(&self) -> &'l str {
        self.label
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn longest_picks_longer() {
        let s1 = String::from("abcd");
        let s2 = "xyz";
        assert_eq!(longest(&s1, s2), "abcd");
        assert_eq!(longest("hi", "yo"), "hi");
    }

    #[test]
    fn first_of_outlives_second_arg() {
        let long_lived = String::from("keep me");
        let res;
        {
            let temp = String::from("gone soon");
            res = first_of(&long_lived, &temp);
        }
        assert_eq!(res, "keep me");
    }

    #[test]
    fn before_sep_outlives_separator() {
        let text = String::from("alpha::beta");
        let part;
        {
            let sep = String::from("::");
            part = before_sep(&text, &sep);
        }
        assert_eq!(part, "alpha");
        assert_eq!(before_sep("plain", ":"), "plain");
    }

    #[test]
    fn tag_returns_label_lifetime() {
        let label = String::from("v1");
        let out;
        {
            let prefix = String::from("rel");
            let tag = Tag { prefix: &prefix, label: &label };
            out = tag.label();
        }
        assert_eq!(out, "v1");
    }
}

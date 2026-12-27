//! # lifetimes1 — Make the borrow relationships explicit
//!
//! This file does NOT compile yet. Add the minimal, **accurate** lifetime
//! annotations (and fix one impossible-borrow bug!) so all tests pass.
//!
//! Pay special attention to `first_of`: the test `first_of_outlives_second_arg`
//! proves the return lifetime must be tied ONLY to `a`, not `b`!

/// Return the longer of two string slices (prefer `a` on ties).
pub fn longest(a: &str, b: &str) -> &str {
    if a.len() >= b.len() { a } else { b }
}

/// Always return `a`; `b` is only used for logging/comparison.
/// The returned reference MUST NOT depend on `b`'s lifetime!
pub fn first_of(a: &str, _b: &str) -> &str {
    a
}

/// Return a slice of `text` up to the first occurrence of `sep` (or all of `text`).
/// Note: `sep`'s lifetime must NOT limit the returned slice's lifetime.
pub fn before_sep(text: &str, sep: &str) -> &str {
    match text.find(sep) {
        Some(idx) => &text[..idx],
        None => text,
    }
}

/// A struct that borrows a greeting prefix and a target name — possibly with
/// different lifetimes. Wait: `greet_target` returns a reference ONLY to `name`!
pub struct Tag {
    pub prefix: &str,
    pub label: &str,
}

impl Tag {
    pub fn label(&self) -> &str {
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

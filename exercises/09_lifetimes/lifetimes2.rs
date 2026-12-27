//! # lifetimes2 — Zero-allocation borrowed parser
//!
//! Build a `ConfigView<'a>` struct that parses `"key=value"` lines from a
//! `&'a str` WITHOUT allocating a single `String`. Every returned slice borrows
//! directly from the original input text.
//!
//! Rules:
//! - Ignore blank lines and lines whose trimmed start is `'#'`.
//! - Trim whitespace around keys and values.
//! - Ignore lines without `'='`.
//! - `get(&self, key)` returns the value for the FIRST matching key (if any),
//!   with lifetime `'a` so callers can keep it after dropping `ConfigView`.

#[derive(Debug)]
pub struct ConfigView<'a> {
    entries: Vec<(&'a str, &'a str)>,
}

impl<'a> ConfigView<'a> {
    pub fn parse(src: &'a str) -> Self {
        todo!()
    }

    pub fn len(&self) -> usize {
        todo!()
    }

    pub fn is_empty(&self) -> bool {
        todo!()
    }

    /// Look up `key` and return a slice with the input's lifetime `'a`.
    pub fn get(&self, key: &str) -> Option<&'a str> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_zero_copy_entries() {
        let raw = "\
# comment line
host = 127.0.0.1
port=8080

ignored line without equals
host = ignored-duplicate
";
        let cfg = ConfigView::parse(raw);
        assert_eq!(cfg.len(), 3);
        assert!(!cfg.is_empty());
        assert_eq!(cfg.get("host"), Some("127.0.0.1"));
        assert_eq!(cfg.get("port"), Some("8080"));
        assert_eq!(cfg.get("missing"), None);
    }

    #[test]
    fn returned_slice_outlives_config_view() {
        let raw = String::from("mode = release\n");
        let val;
        {
            let cfg = ConfigView::parse(&raw);
            val = cfg.get("mode").unwrap();
            // Check that `val` really points into `raw` (zero allocation).
            let start = raw.as_ptr() as usize;
            let end = start + raw.len();
            assert!((start..end).contains(&(val.as_ptr() as usize)));
        }
        assert_eq!(val, "release");
    }

    #[test]
    fn empty_input() {
        let cfg = ConfigView::parse("   \n# only comments\n");
        assert!(cfg.is_empty());
        assert_eq!(cfg.get("a"), None);
    }
}

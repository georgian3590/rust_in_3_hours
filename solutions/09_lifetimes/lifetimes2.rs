//! # lifetimes2 — Zero-allocation borrowed parser
//!
//! Reference solution.

#[derive(Debug)]
pub struct ConfigView<'a> {
    entries: Vec<(&'a str, &'a str)>,
}

impl<'a> ConfigView<'a> {
    pub fn parse(src: &'a str) -> Self {
        let entries = src
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .filter_map(|line| {
                let (k, v) = line.split_once('=')?;
                Some((k.trim(), v.trim()))
            })
            .collect();
        Self { entries }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn get(&self, key: &str) -> Option<&'a str> {
        self.entries.iter().find(|(k, _)| *k == key).map(|(_, v)| *v)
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
